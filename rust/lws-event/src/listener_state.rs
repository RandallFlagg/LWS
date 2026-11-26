//! Listener state with pending-list mutation during dispatch.
//!
//! Reimplements the C++ `LWS::internal::ListenerState` idiomatically in Rust.
//! Uses `Rc<ListenerState>` for shared ownership and `Weak<ListenerState>` in
//! `EventConnection` handles — no `shared_ptr`/`weak_ptr` clone soup.
//!
//! Callbacks are invoked via `RefCell::replace` so no `RefMut` is held during
//! the call, allowing reentrant dispatch (matching C++ `std::function`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use lws_core::event::{AnyEvent, EventCallback, EventResponse};

/// A single listener registration.
struct Listener {
    id: u64,
    callback: RefCell<EventCallback>,
    connected: Cell<bool>,
}

impl Listener {
    fn new(id: u64, callback: EventCallback) -> Rc<Self> {
        Rc::new(Self {
            id,
            callback: RefCell::new(callback),
            connected: Cell::new(true),
        })
    }

    /// Invoke the callback without holding a `RefMut` during the call.
    /// Uses `replace` to swap out the callback, call it, then swap it back.
    fn invoke(&self, event: &AnyEvent) -> EventResponse {
        let mut cb = self
            .callback
            .replace(Box::new(|_| EventResponse::Unhandled));
        let result = cb(event);
        self.callback.replace(cb);
        result
    }
}

/// Internal mutable state of a `ListenerState`.
///
/// All fields use `Cell`/`RefCell` for interior mutability, matching the
/// thread-affine model (enforced by `EventConnection::thread_id` checks).
struct ListenerStateInner {
    listeners: RefCell<Vec<Rc<Listener>>>,
    pending: RefCell<Option<Vec<Rc<Listener>>>>,
    depth: Cell<u32>,
    dirty: Cell<bool>,
    publishing: Cell<bool>,
    closed: Cell<bool>,
    next_id: Cell<u64>,
}

impl ListenerStateInner {
    fn new() -> Self {
        Self {
            listeners: RefCell::new(Vec::new()),
            pending: RefCell::new(None),
            depth: Cell::new(0),
            dirty: Cell::new(false),
            publishing: Cell::new(false),
            closed: Cell::new(false),
            next_id: Cell::new(1),
        }
    }

    /// Add a listener. During dispatch, goes to the pending list.
    fn add(&self, callback: EventCallback, before_user: bool) -> u64 {
        if self.closed.get() {
            return 0;
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let listener = Listener::new(id, callback);

        if self.depth.get() == 0 && !self.publishing.get() {
            let mut list = self.listeners.borrow_mut();
            if before_user {
                list.insert(0, listener);
            } else {
                list.push(listener);
            }
        } else {
            self.ensure_pending();
            let mut list = self.pending.borrow_mut();
            let pending = list.as_mut().unwrap();
            if before_user {
                pending.insert(0, listener);
            } else {
                pending.push(listener);
            }
            self.dirty.set(true);
        }
        id
    }

    fn ensure_pending(&self) {
        if self.pending.borrow().is_none() {
            let active = self.listeners.borrow();
            let replacement: Vec<Rc<Listener>> = active.as_slice().to_vec();
            *self.pending.borrow_mut() = Some(replacement);
        }
    }

    /// Mark a listener as disconnected. Actual removal happens on flush.
    fn remove(&self, id: u64) {
        let mut dirty = false;
        {
            let list = self.listeners.borrow();
            for l in list.iter() {
                if l.id == id && l.connected.get() {
                    l.connected.set(false);
                    dirty = true;
                    break;
                }
            }
        }
        if !dirty {
            if let Some(pending) = self.pending.borrow().as_ref() {
                for l in pending.iter() {
                    if l.id == id && l.connected.get() {
                        l.connected.set(false);
                        dirty = true;
                        break;
                    }
                }
            }
        }
        self.dirty.set(self.dirty.get() || dirty);
        self.flush_if_idle();
    }

    /// Mark all listeners as disconnected.
    fn close(&self) {
        if self.closed.get() {
            return;
        }
        self.closed.set(true);
        {
            let list = self.listeners.borrow();
            for l in list.iter() {
                l.connected.set(false);
            }
        }
        if let Some(pending) = self.pending.borrow().as_ref() {
            for l in pending.iter() {
                l.connected.set(false);
            }
        }
        self.dirty.set(true);
        self.flush_if_idle();
    }

    fn is_closed(&self) -> bool {
        self.closed.get()
    }

    /// Check if a listener ID is still connected.
    fn contains(&self, id: u64) -> bool {
        if self.closed.get() {
            return false;
        }
        let found = self.contains_in(&self.listeners.borrow(), id);
        if found {
            return true;
        }
        self.contains_in_pending(id)
    }

    fn contains_in(&self, list: &[Rc<Listener>], id: u64) -> bool {
        list.iter().any(|l| l.id == id && l.connected.get())
    }

    fn contains_in_pending(&self, id: u64) -> bool {
        if let Some(pending) = self.pending.borrow().as_ref() {
            self.contains_in(pending, id)
        } else {
            false
        }
    }

    /// Dispatch an event to all connected listeners.
    ///
    /// Returns `EventResponse::Handled` if a non-lifecycle listener handled it,
    /// otherwise `Unhandled`.
    fn dispatch(&self, event: &AnyEvent) -> EventResponse {
        let destroying = matches!(event, AnyEvent::WindowDestroying(_));
        let lifecycle = destroying || matches!(event, AnyEvent::WindowDestroyed(_));

        // Lifecycle events during close dispatch to the pending list (new cleanup listeners);
        // otherwise dispatch to the active list.
        let use_pending = lifecycle && self.pending.borrow().is_some();
        let list: Vec<Rc<Listener>> = if use_pending {
            self.pending.borrow().as_ref().unwrap().clone()
        } else {
            self.listeners.borrow().clone()
        };

        self.depth.set(self.depth.get() + 1);

        let mut result = EventResponse::Unhandled;
        for listener in &list {
            if self.closed.get() && !lifecycle {
                break;
            }
            if !listener.connected.get() {
                continue;
            }
            let cb_response = listener.invoke(event);
            if !destroying && cb_response == EventResponse::Handled {
                result = EventResponse::Handled;
                break;
            }
        }

        self.depth.set(self.depth.get() - 1);

        if self.depth.get() == 0 && self.dirty.get() {
            self.flush_if_idle();
        }

        result
    }

    /// Flush pending changes when not dispatching and dirty.
    fn flush_if_idle(&self) {
        if self.depth.get() != 0 || self.publishing.get() || !self.dirty.get() {
            return;
        }
        self.publishing.set(true);
        while self.dirty.get() {
            self.dirty.set(false);
            if self.closed.get() {
                // Detach both channels before releasing any captures.
                *self.listeners.borrow_mut() = Vec::new();
                *self.pending.borrow_mut() = None;
            } else {
                // Publish pending into active.
                if let Some(pending) = self.pending.borrow_mut().take() {
                    *self.listeners.borrow_mut() = pending;
                }
                self.compact(&self.listeners);
            }
        }
        self.publishing.set(false);
    }

    /// Remove disconnected listeners and release their callbacks.
    fn compact(&self, list: &RefCell<Vec<Rc<Listener>>>) {
        let mut kept: Vec<Rc<Listener>> = Vec::new();
        {
            let current = list.borrow();
            for l in current.iter() {
                if l.connected.get() {
                    kept.push(Rc::clone(l));
                }
                // Dropped listeners release their callbacks here.
            }
        }
        *list.borrow_mut() = kept;
    }
}

/// Public handle to listener state, reference-counted for sharing with connections.
pub struct ListenerState {
    inner: ListenerStateInner,
}

impl ListenerState {
    pub fn new() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            inner: ListenerStateInner::new(),
        }))
    }

    pub fn add(&self, callback: EventCallback, before_user: bool) -> u64 {
        self.inner.add(callback, before_user)
    }

    pub fn remove(&self, id: u64) {
        self.inner.remove(id)
    }

    pub fn close(&self) {
        self.inner.close()
    }

    pub fn is_closed(&self) -> bool {
        self.inner.is_closed()
    }

    pub fn contains(&self, id: u64) -> bool {
        self.inner.contains(id)
    }

    pub fn dispatch(&self, event: &AnyEvent) -> EventResponse {
        self.inner.dispatch(event)
    }

    pub fn flush_if_idle(&self) {
        self.inner.flush_if_idle()
    }
}

/// Event connection handle — thread-affine, movable, disconnectable.
///
/// Holds a `Weak` reference to the listener state so it doesn't keep the
/// state alive after the owning window is destroyed.
pub struct EventConnection {
    state: Weak<RefCell<ListenerState>>,
    listener_id: u64,
    thread_id: std::thread::ThreadId,
    bound: bool,
}

impl EventConnection {
    pub fn new(state: &Rc<RefCell<ListenerState>>, listener_id: u64) -> Self {
        Self {
            state: Rc::downgrade(state),
            listener_id,
            thread_id: std::thread::current().id(),
            bound: true,
        }
    }

    pub fn disconnect(&mut self) {
        if !self.bound {
            return;
        }
        assert_eq!(
            std::thread::current().id(),
            self.thread_id,
            "EventConnection used on wrong thread"
        );
        if let Some(state) = self.state.upgrade() {
            state.borrow().remove(self.listener_id);
        }
        self.bound = false;
    }

    pub fn is_connected(&self) -> bool {
        if !self.bound {
            return false;
        }
        assert_eq!(
            std::thread::current().id(),
            self.thread_id,
            "EventConnection used on wrong thread"
        );
        match self.state.upgrade() {
            Some(state) => state.borrow().contains(self.listener_id),
            None => false,
        }
    }
}

impl Drop for EventConnection {
    fn drop(&mut self) {
        // Best-effort disconnect on drop; thread assertion is skipped in drop
        // to avoid panics during unwinding on a different thread.
        if self.bound {
            if let Some(state) = self.state.upgrade() {
                state.borrow().remove(self.listener_id);
            }
            self.bound = false;
        }
    }
}

// EventConnection is intentionally move-only: no Clone, no Copy.

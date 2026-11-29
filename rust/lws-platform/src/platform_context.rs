//! PlatformContext — owns backend, UI thread, task queue, message loop, failure state.
//!
//! All mutable state uses interior mutability so Window can borrow &PlatformContext
//! and still trigger state changes (create, destroy, dispatch, etc.).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::mpsc;

use lws_core::event::{AnyEvent, EventCallback, EventResponse};
use lws_core::result::Result as LwsError;
use lws_core::window_types::LogicalSize;
use lws_event::ListenerState;

use crate::backend::{Backend, BackendResult, LoopResult, MonitorInfo};

/// Convenience type: std::result::Result with LwsError as the error type.
type LwsResult<T> = std::result::Result<T, LwsError>;

/// Optional platform features that can be queried at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PlatformFeature {
    WindowIcon,
}

/// Unhandled exception handler type.
pub type UnhandledExceptionHandler = Box<dyn Fn(std::panic::Location<'static>) + Send + Sync>;

/// PlatformContext — the central object owning the backend, thread affinity,
/// task queue, failure state, and shared listener state.
pub struct PlatformContext {
    pub(crate) backend: RefCell<Option<Box<dyn Backend>>>,
    thread_id: Cell<std::thread::ThreadId>,
    initialized: Cell<bool>,
    shutdown: Cell<bool>,
    failure: RefCell<Option<LwsError>>,
    quit_requested: Cell<bool>,
    listeners: Rc<RefCell<ListenerState>>,
    task_sender: mpsc::Sender<Box<dyn FnOnce() + Send>>,
    task_receiver: mpsc::Receiver<Box<dyn FnOnce() + Send>>,
    exception_handler: RefCell<Option<UnhandledExceptionHandler>>,
}

impl PlatformContext {
    pub fn new() -> Rc<RefCell<Self>> {
        let (tx, rx) = mpsc::channel();
        let listeners = ListenerState::new();
        Rc::new(RefCell::new(Self {
            backend: RefCell::new(None),
            thread_id: Cell::new(std::thread::current().id()),
            initialized: Cell::new(false),
            shutdown: Cell::new(false),
            failure: RefCell::new(None),
            quit_requested: Cell::new(false),
            listeners,
            task_sender: tx,
            task_receiver: rx,
            exception_handler: RefCell::new(None),
        }))
    }

    /// Initialize with a backend.
    pub fn init(&self, backend: Box<dyn Backend>) -> LwsResult<()> {
        if self.shutdown.get() {
            return Err(LwsError::InvalidState);
        }
        if self.initialized.get() {
            return Err(LwsError::AlreadyCreated);
        }
        self.thread_id.set(std::thread::current().id());
        *self.backend.borrow_mut() = Some(backend);
        self.initialized.set(true);
        Ok(())
    }

    /// Returns true if the context has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.get()
    }

    /// Get the backend ID, or Undefined if not initialized.
    pub fn backend_id(&self) -> lws_core::enums::BackendId {
        self.backend
            .borrow()
            .as_ref()
            .map_or(lws_core::enums::BackendId::Undefined, |b| b.backend_id())
    }

    /// Returns true if this is the context thread.
    pub fn is_current_thread(&self) -> bool {
        std::thread::current().id() == self.thread_id.get()
    }

    /// Post a task to run on the context thread.
    pub fn post_task<F>(&self, task: F) -> LwsResult<()>
    where
        F: FnOnce() + Send + 'static,
    {
        if self.shutdown.get() || self.get_failure().is_some() {
            return Err(LwsError::InvalidState);
        }
        self.task_sender
            .send(Box::new(task))
            .map_err(|_| LwsError::Failure)
    }

    /// Request quit — sets sticky quit state, message loop will return Quit.
    pub fn request_quit(&self) {
        self.quit_requested.set(true);
    }

    /// Run the message loop. Returns LoopResult::Quit after RequestQuit.
    pub fn run_message_loop(&self) -> LoopResult {
        if !self.is_current_thread() {
            return LoopResult::Continue;
        }
        if self.quit_requested.get() {
            return LoopResult::Quit;
        }
        let backend = self.backend.borrow();
        let backend = match backend.as_ref() {
            Some(b) => b,
            None => return LoopResult::Continue,
        };
        backend.run_message_loop()
    }

    /// Process pending messages without blocking.
    pub fn process_messages(&self) -> LoopResult {
        if !self.is_current_thread() {
            return LoopResult::Continue;
        }
        let backend = self.backend.borrow();
        if let Some(b) = backend.as_ref() {
            b.process_messages();
        }
        drop(backend);
        if self.failure.borrow().is_some() {
            return LoopResult::Failed;
        }
        if self.quit_requested.get() {
            // Quit is sticky — do not drain tasks; they run during Shutdown.
            return LoopResult::Quit;
        }
        // Drain pending tasks, stopping on failure
        while let Ok(task) = self.task_receiver.try_recv() {
            task();
            if self.failure.borrow().is_some() {
                return LoopResult::Failed;
            }
        }
        LoopResult::Continue
    }

    /// Get the first backend failure, if any.
    pub fn get_failure(&self) -> Option<LwsError> {
        self.failure.borrow().clone()
    }

    /// Report a backend failure (sticky — first failure is retained).
    pub fn report_failure(&self, error: LwsError) {
        if self.failure.borrow().is_none() {
            *self.failure.borrow_mut() = Some(error);
        }
    }

    /// Shutdown — terminal operation. Idempotent: returns Ok even if already shut down.
    /// Drains ALL accepted tasks (matching C++).
    pub fn shutdown(&self) -> LwsResult<()> {
        if self.shutdown.get() {
            return Ok(());
        }
        self.shutdown.set(true);
        self.backend.borrow_mut().take();
        // Drain all pending tasks
        while let Ok(task) = self.task_receiver.try_recv() {
            task();
        }
        Ok(())
    }

    /// Is the context shut down?
    pub fn is_shutdown(&self) -> bool {
        self.shutdown.get()
    }

    /// Get the shared listener state (for Window::Listen).
    pub fn listeners(&self) -> Rc<RefCell<ListenerState>> {
        Rc::clone(&self.listeners)
    }

    /// Dispatch an event through the shared listener state.
    pub fn dispatch(&self, event: &AnyEvent) -> EventResponse {
        self.listeners.borrow().dispatch(event)
    }

    /// Add a listener to the shared state.
    pub fn add_listener(&self, callback: EventCallback, before_user: bool) -> u64 {
        if self.get_failure().is_some() {
            return 0;
        }
        self.listeners.borrow().add(callback, before_user)
    }

    /// Remove a listener by ID.
    pub fn remove_listener(&self, id: u64) {
        self.listeners.borrow().remove(id)
    }

    /// Close all listeners.
    pub fn close_listeners(&self) {
        self.listeners.borrow().close()
    }

    /// Returns true if the context is usable (initialized and not shut down).
    pub fn is_usable(&self) -> bool {
        self.initialized.get() && !self.shutdown.get()
    }

    /// Query whether an optional platform feature is supported.
    pub fn supports(&self, _feature: PlatformFeature) -> Option<bool> {
        // Mock backend supports WindowIcon
        match _feature {
            PlatformFeature::WindowIcon => Some(true),
        }
    }

    /// Returns the primary monitor, if any.
    pub fn get_primary_monitor(&self) -> Option<MonitorInfo> {
        let backend = self.backend.borrow();
        let backend = match backend.as_ref() {
            Some(b) => b,
            None => return None,
        };
        let monitors = backend.get_monitors(false).ok()?;
        drop(backend);
        monitors.into_iter().find(|m| m.is_primary)
    }

    /// Create a popup surface for dropdowns, context menus, and submenus.
    pub fn create_popup(
        &self,
        parent_x: i32,
        parent_y: i32,
        width: i32,
        height: i32,
    ) -> LwsResult<()> {
        let backend = self.backend.borrow();
        let backend = match backend.as_ref() {
            Some(b) => b,
            None => return Err(LwsError::PlatformNotInitialized),
        };
        let result = backend.create_popup(parent_x, parent_y, width, height);
        drop(backend);
        result
    }

    /// Set the unhandled exception handler.
    pub fn set_unhandled_exception_handler(&self, _handler: Option<UnhandledExceptionHandler>) {
        *self.exception_handler.borrow_mut() = _handler;
    }
}

impl Drop for PlatformContext {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

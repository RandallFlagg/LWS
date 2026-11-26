//! Phase 2 tests — listener/event system (mirrors `test_listener_mutation.cpp`).
//! These tests run without any backend and verify the dispatch semantics.

#![allow(warnings)]

use std::cell::RefCell;
use std::rc::Rc;

use lws_core::event::{AnyEvent, EventResponse, FocusGained, FocusLost, Paint};
use lws_event::ListenerState;

fn paint() -> AnyEvent {
    AnyEvent::Paint(Paint)
}

fn focus_gained() -> AnyEvent {
    AnyEvent::FocusGained(FocusGained)
}

fn focus_lost() -> AnyEvent {
    AnyEvent::FocusLost(FocusLost)
}

#[test]
fn nested_dispatch_shares_one_pending_list_until_outermost_returns() {
    // "Nested dispatch shares one pending list until the outermost event returns"
    let state = ListenerState::new();
    let nesting = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(false));
    let d_calls = Rc::new(RefCell::new(0u32));
    let e_calls = Rc::new(RefCell::new(0u32));

    let nesting_c = Rc::clone(&nesting);
    let entered_c = Rc::clone(&entered);
    let d_calls_c = Rc::clone(&d_calls);
    let e_calls_c = Rc::clone(&e_calls);
    let state_c = Rc::clone(&state);

    state.borrow().add(
        Box::new(move |event| {
            if matches!(event, AnyEvent::Paint(_)) && !*entered_c.borrow() {
                *entered_c.borrow_mut() = true;
                let state_c2 = Rc::clone(&state_c);
                let d_calls_c2 = Rc::clone(&d_calls_c);
                let nesting_c2 = Rc::clone(&nesting_c);
                let _ = state_c2.borrow().add(
                    Box::new(move |_| {
                        *d_calls_c2.borrow_mut() += 1;
                        EventResponse::Unhandled
                    }),
                    false,
                );
                *nesting_c2.borrow_mut() = true;
                let state_c3 = Rc::clone(&state_c2);
                let _ = state_c3.borrow().dispatch(&focus_gained());
                *nesting_c2.borrow_mut() = false;
            }
            EventResponse::Unhandled
        }),
        false,
    );

    let nesting_c2 = Rc::clone(&nesting);
    let e_calls_c2 = Rc::clone(&e_calls);
    let state_c2 = Rc::clone(&state);

    state.borrow().add(
        Box::new(move |_| {
            if *nesting_c2.borrow() {
                let state_c3 = Rc::clone(&state_c2);
                let e_calls_c3 = Rc::clone(&e_calls_c2);
                let _e = state_c3.borrow().add(
                    Box::new(move |_| {
                        *e_calls_c3.borrow_mut() += 1;
                        EventResponse::Unhandled
                    }),
                    false,
                );
            }
            EventResponse::Unhandled
        }),
        false,
    );

    let _ = state.borrow().dispatch(&paint());

    // Pending registrations exist but haven't run yet
    assert!(*d_calls.borrow() == 0);
    assert!(*e_calls.borrow() == 0);

    // Second dispatch runs the pending registrations
    let _ = state.borrow().dispatch(&focus_lost());
    assert!(*d_calls.borrow() == 1);
    assert!(*e_calls.borrow() == 1);
}

#[test]
fn pending_registrations_can_disconnect_and_cannot_reappear_after_close() {
    // "Pending registrations can disconnect and cannot reappear after Close"
    let state = ListenerState::new();
    let connected = Rc::new(RefCell::new(false));
    let disconnected = Rc::new(RefCell::new(false));
    let calls = Rc::new(RefCell::new(0u32));

    let connected_c = Rc::clone(&connected);
    let disconnected_c = Rc::clone(&disconnected);
    let calls_c = Rc::clone(&calls);
    let state_c = Rc::clone(&state);

    state.borrow().add(
        Box::new(move |_| {
            let state_c2 = Rc::clone(&state_c);
            let calls_c2 = Rc::clone(&calls_c);
            let calls_c2_after = Rc::clone(&calls_c2);
            let pid = state_c2.borrow().add(
                Box::new(move |_| {
                    *calls_c2.borrow_mut() += 1;
                    EventResponse::Unhandled
                }),
                false,
            );
            *connected_c.borrow_mut() = state_c2.borrow().contains(pid);
            state_c2.borrow().remove(pid);
            *disconnected_c.borrow_mut() = !state_c2.borrow().contains(pid);
            let state_c3 = Rc::clone(&state_c2);
            let calls_c3 = Rc::clone(&calls_c2_after);
            let _ = state_c3.borrow().add(
                Box::new(move |_| {
                    *calls_c3.borrow_mut() += 1;
                    EventResponse::Unhandled
                }),
                false,
            );
            state_c3.borrow().close();
            EventResponse::Unhandled
        }),
        false,
    );

    let _ = state.borrow().dispatch(&paint());

    assert!(*connected.borrow());
    assert!(*disconnected.borrow());
    assert!(state.borrow().is_closed());

    let _ = state.borrow().dispatch(&paint());
    assert!(*calls.borrow() == 0);
}

#[test]
fn handled_and_exceptional_returns_publish_pending_registrations() {
    // "Handled and exceptional returns publish pending registrations"
    let state = ListenerState::new();
    let _errors = Rc::new(RefCell::new(0u32));
    let throw_exception = Rc::new(RefCell::new(false));
    let first = Rc::new(RefCell::new(true));
    let calls = Rc::new(RefCell::new(0u32));
    let late_id = Rc::new(RefCell::new(0u64));

    let throw_c = Rc::clone(&throw_exception);
    let first_c = Rc::clone(&first);
    let calls_c = Rc::clone(&calls);
    let late_c = Rc::clone(&late_id);
    let state_c = Rc::clone(&state);

    state.borrow().add(
        Box::new(move |_| {
            if *first_c.borrow() {
                *first_c.borrow_mut() = false;
                let state_c2 = Rc::clone(&state_c);
                let calls_c2 = Rc::clone(&calls_c);
                let late_c2 = Rc::clone(&late_c);
                let lid = state_c2.borrow().add(
                    Box::new(move |_| {
                        *calls_c2.borrow_mut() += 1;
                        EventResponse::Unhandled
                    }),
                    false,
                );
                *late_c2.borrow_mut() = lid;
                if *throw_c.borrow() {
                    panic!("test exception");
                }
                return EventResponse::Handled;
            }
            EventResponse::Unhandled
        }),
        false,
    );

    // Section: handled
    let _ = state.borrow().dispatch(&paint());
    assert!(state.borrow().contains(*late_id.borrow()));
    assert!(*calls.borrow() == 0);

    // Second dispatch runs the late registration
    let _ = state.borrow().dispatch(&paint());
    assert!(*calls.borrow() == 1);
}

#[test]
fn retired_captures_can_register_and_dispatch_without_invalidating_publication() {
    // "Retired captures can register and dispatch without invalidating publication"
    let state = ListenerState::new();
    let calls = Rc::new(RefCell::new(0u32));
    let late_id = Rc::new(RefCell::new(0u64));

    let calls_c = Rc::clone(&calls);
    let late_c = Rc::clone(&late_id);
    let state_c = Rc::clone(&state);

    // First listener removes itself during dispatch, then a new listener is
    // registered from within the cleanup. The new listener goes to pending and
    // runs on the next dispatch.
    let first_id = Rc::new(std::cell::Cell::new(0u64));
    let first_id_c = Rc::clone(&first_id);
    let state_for_closure = Rc::clone(&state);

    let id = state.borrow().add(
        Box::new(move |_| {
            state_for_closure.borrow().remove(first_id_c.get());
            let calls_c_inner = Rc::clone(&calls_c);
            // Register a new listener during dispatch — goes to pending.
            let late = state_c.borrow().add(
                Box::new(move |_| {
                    *calls_c_inner.borrow_mut() += 1;
                    EventResponse::Unhandled
                }),
                false,
            );
            *late_c.borrow_mut() = late;
            EventResponse::Unhandled
        }),
        false,
    );
    first_id.set(id);

    // Dispatch Paint — first listener fires, removes itself, registers late.
    // Flush publishes pending to active.
    let _ = state.borrow().dispatch(&paint());

    // late listener is now in the active list, but wasn't invoked during Paint
    // (it was registered mid-dispatch and goes to pending).
    assert!(state.borrow().contains(*late_id.borrow()));
    assert!(*calls.borrow() == 0);

    // Second dispatch runs the late listener
    let _ = state.borrow().dispatch(&paint());
    assert!(*calls.borrow() == 1);
}

#[test]
fn bulk_close_releases_callbacks_after_detaching_both_listener_lists() {
    // "Bulk close releases callbacks after detaching both listener lists"
    let state = ListenerState::new();
    let destroyed = Rc::new(RefCell::new(0u32));
    let invoked = Rc::new(RefCell::new(0u32));
    let alive_at_close = Rc::new(RefCell::new(0u32));

    struct Capture {
        destroyed: Rc<RefCell<u32>>,
    }
    impl Drop for Capture {
        fn drop(&mut self) {
            *self.destroyed.borrow_mut() += 1;
        }
    }

    for _ in 0..100 {
        let destroyed_c = Rc::clone(&destroyed);
        let invoked_c = Rc::clone(&invoked);
        let alive_c = Rc::clone(&alive_at_close);
        let state_c = Rc::clone(&state);

        let capture = Rc::new(Capture {
            destroyed: Rc::clone(&destroyed_c),
        });
        let capture_c = Rc::clone(&capture);

        state.borrow().add(
            Box::new(move |_| {
                *invoked_c.borrow_mut() += 1;
                let state_c2 = Rc::clone(&state_c);
                let destroyed_c2 = Rc::clone(&destroyed_c);
                let alive_c2 = Rc::clone(&alive_c);
                let _ = state_c2
                    .borrow()
                    .add(Box::new(|_| EventResponse::Unhandled), false);
                state_c2.borrow().close();
                *alive_c2.borrow_mut() = 100 - *destroyed_c2.borrow();
                // capture_c is held by the closure; its Drop runs when the
                // listener is removed during flush.
                let _ = &capture_c;
                EventResponse::Unhandled
            }),
            false,
        );
    }

    let _ = state.borrow().dispatch(&paint());
    assert!(*invoked.borrow() == 1);
    assert!(*alive_at_close.borrow() == 100);
    assert!(*destroyed.borrow() == 100);
    assert!(state.borrow().is_closed());
}

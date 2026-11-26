//! Wayland platform dispatch / event queue.

use lws_core::event::{AnyEvent, EventResponse};
use lws_platform::platform_context::PlatformContext;

use std::cell::RefCell;
use std::rc::Rc;

/// Wayland platform dispatch — dispatches the Wayland event queue and routes
/// portable events to the shared listener state.
pub struct PlatformDispatchWayland {
    context: Rc<RefCell<PlatformContext>>,
    event_queue: RefCell<Option<wayland_client::EventQueue>>,
}

impl PlatformDispatchWayland {
    pub fn new(context: Rc<RefCell<PlatformContext>>) -> Self {
        Self {
            context,
            event_queue: RefCell::new(None),
        }
    }

    /// Dispatch one round of Wayland events.
    pub fn dispatch(&self) {
        if let Some(mut eq) = self.event_queue.borrow_mut().take() {
            eq.dispatch().ok();
            self.event_queue.replace(Some(eq));
        }
        self.context.borrow().process_messages();
    }

    /// Dispatch a portable event to the shared listener state.
    pub fn dispatch_event(&self, event: &AnyEvent) -> EventResponse {
        self.context.borrow().dispatch(event)
    }

    /// Request quit — will cause the message loop to return LoopResult::Quit.
    pub fn request_quit(&self) {
        self.context.borrow().request_quit();
    }
}

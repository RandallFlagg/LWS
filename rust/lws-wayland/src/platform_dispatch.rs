//! Wayland platform dispatch / event queue.

use lws_core::event::{AnyEvent, EventResponse};
use lws_platform::platform_context::PlatformContext;

use std::cell::RefCell;
use std::rc::Rc;

/// Wayland platform dispatch — dispatches the Wayland event queue and routes
/// portable events to the shared listener state.
pub struct PlatformDispatchWayland {
    context: Rc<RefCell<PlatformContext>>,
}

impl PlatformDispatchWayland {
    pub fn new(context: Rc<RefCell<PlatformContext>>) -> Self {
        Self { context }
    }

    /// Dispatch one round of Wayland events.
    pub fn dispatch(&self) {
        // Wayland event queue dispatch requires full protocol implementation
        // with Dispatch trait for each interface. For now, just drain tasks.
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

//! Win32 platform dispatch / message loop.

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::result::Result as LwsResult;
use lws_platform::platform_context::PlatformContext;

use std::rc::Rc;

/// Win32 platform dispatch — pumps the native message queue and dispatches
/// portable events to the listener state.
pub struct PlatformDispatchWin32 {
    context: Rc<std::cell::RefCell<PlatformContext>>,
}

impl PlatformDispatchWin32 {
    pub fn new(context: Rc<std::cell::RefCell<PlatformContext>>) -> Self {
        Self { context }
    }

    /// Pump one iteration of the message loop.
    pub fn pump(&self) {
        // Process all pending Win32 messages, then drain tasks
        self.context.borrow().process_messages();
    }

    /// Dispatch a portable event to the shared listener state.
    pub fn dispatch_event(&self, event: &AnyEvent) -> EventResponse {
        self.context.borrow().dispatch(event)
    }

    /// Request quit — will cause run_message_loop to return LoopResult::Quit.
    pub fn request_quit(&self) {
        self.context.borrow().request_quit();
    }
}

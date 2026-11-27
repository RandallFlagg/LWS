//! Hello LWS example — ported from C++ example.cpp.
//!
//! Creates a window, listens for destroy events, runs the message loop,
//! then shuts down cleanly.

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::LogicalSize;
use lws_platform::backend::Backend;
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Debug)]
struct MockBackend {
    created: Cell<bool>,
    destroyed: Cell<bool>,
}

impl MockBackend {
    fn new() -> Self {
        Self {
            created: Cell::new(false),
            destroyed: Cell::new(false),
        }
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl Backend for MockBackend {
    fn backend_id(&self) -> lws_core::enums::BackendId {
        lws_core::enums::BackendId::Win32
    }

    fn create_window(&self) -> lws_platform::backend::BackendResult<()> {
        self.created.set(true);
        Ok(())
    }

    fn destroy_window(&self) {
        self.destroyed.set(true);
        self.created.set(false);
    }

    fn run_message_loop(&self) -> lws_platform::backend::LoopResult {
        lws_platform::backend::LoopResult::Continue
    }

    fn process_messages(&self) {}

    fn get_client_area_metrics(
        &self,
    ) -> lws_platform::backend::BackendResult<lws_core::window_types::ClientAreaMetrics> {
        Ok(lws_core::window_types::ClientAreaMetrics {
            logical: LogicalSize::new(800, 600),
            pixels: Some(lws_core::window_types::PixelSize::new(800, 600)),
        })
    }

    fn request_placement(
        &self,
        _position: Option<lws_core::window_types::Point>,
        _client_size: Option<lws_core::window_types::LogicalSize>,
    ) -> lws_platform::backend::BackendResult<()> {
        Ok(())
    }

    fn get_monitors(
        &self,
        _allow_refresh: bool,
    ) -> lws_platform::backend::BackendResult<Vec<lws_platform::backend::MonitorInfo>> {
        Ok(vec![lws_platform::backend::MonitorInfo {
            name: "mock-0".to_string(),
            logical_size: LogicalSize::new(1920, 1080),
            pixel_size: lws_core::window_types::PixelSize::new(1920, 1080),
            scale: 1.0,
            is_primary: true,
        }])
    }

    fn request_show_state(
        &self,
        _state: lws_core::window_show_state::WindowShowState,
    ) -> lws_platform::backend::BackendResult<()> {
        Ok(())
    }

    fn present_bitmap(
        &self,
        _buffer: &[u8],
        _width: u32,
        _height: u32,
        _stride: u32,
    ) -> lws_platform::backend::BackendResult<()> {
        Ok(())
    }
}

fn main() {
    let context = PlatformContext::new();
    context
        .borrow()
        .init(Box::new(MockBackend::new()))
        .expect("Failed to initialize platform context");

    let window = Window::new(&context);
    window.set_title("Hello LWS").expect("Failed to set title");
    window
        .set_background_color(lws_core::bitmap::Color::new(255, 0, 0, 255))
        .expect("Failed to set background color");
    window.set_visible(true).expect("Failed to show window");

    let context_rc = Rc::clone(&context);
    let connection = window.listen(Box::new(move |event| {
        if matches!(event, AnyEvent::WindowDestroyed(_)) {
            context_rc.borrow().request_quit();
        }
        EventResponse::Unhandled
    }));

    if connection.is_none() {
        eprintln!("Failed to listen for window events");
        return;
    }

    if window.create().is_err() {
        eprintln!("Failed to create window");
        return;
    }

    if context.borrow().run_message_loop() == lws_platform::backend::LoopResult::Failed {
        eprintln!("Message loop failed");
        return;
    }

    if window.destroy().is_err() {
        eprintln!("Failed to destroy window");
    }

    if context.borrow().shutdown().is_err() {
        eprintln!("Failed to shutdown platform context");
    }
}

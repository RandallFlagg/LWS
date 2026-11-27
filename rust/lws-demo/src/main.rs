//! LWSUI Demo — simplified port of C++ demo.cpp Showcase.
//!
//! Demonstrates core controls through UIHost on a single window.

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::LogicalSize;
use lws_platform::backend::Backend;
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;
use lws_ui::host::UIHost;
use lws_ui::theme::Theme;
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
    // Initialize platform context
    let context = PlatformContext::new();
    context
        .borrow()
        .init(Box::new(MockBackend::new()))
        .expect("Failed to initialize platform context");

    // Create main window wrapped in Rc<RefCell> for host
    let window = Rc::new(std::cell::RefCell::new(Window::new(&context)));
    window
        .borrow()
        .set_title("LWSUI Demo")
        .expect("Failed to set title");
    window
        .borrow()
        .set_visible(true)
        .expect("Failed to show window");

    // Create UIHost with light theme
    let theme = Theme::default_preset(lws_ui::theme::ThemePreset::Light);
    let host = UIHost::new(&window, theme);

    // Set a Label as root control
    host.set_root(Box::new(lws_ui::label::Label::new("LWSUI Demo")));

    // Connect window destroy event to quit
    let context_rc = Rc::clone(&context);
    window.borrow().listen(Box::new(move |event| {
        if matches!(event, AnyEvent::WindowDestroyed(_)) {
            context_rc.borrow().request_quit();
        }
        EventResponse::Unhandled
    }));

    if window.borrow().create().is_err() {
        eprintln!("Failed to create window");
        return;
    }

    // Run initial layout and render
    host.update();

    // Run message loop
    if context.borrow().run_message_loop() == lws_platform::backend::LoopResult::Failed {
        eprintln!("Message loop failed");
        return;
    }

    // Cleanup
    if window.borrow().destroy().is_err() {
        eprintln!("Failed to destroy window");
    }
    if context.borrow().shutdown().is_err() {
        eprintln!("Failed to shutdown platform context");
    }

    println!("LWSUI Demo exited cleanly.");
}

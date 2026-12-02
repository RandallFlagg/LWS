//! Hello LWS example — ported from C++ example.cpp.
//!
//! Creates a window, listens for destroy events, runs the message loop,
//! then shuts down cleanly.
//!
//! Uses the real platform backend (Win32 on Windows, Wayland on Linux)
//! instead of a test double, so the window actually appears on screen.

use lws_core::bitmap::Color;
use lws_core::enums::WindowStyle;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::LogicalSize;
use lws_platform::backend::Backend;
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;
use lws_ui::canvas::{Canvas, RasterCanvas};
use std::rc::Rc;

fn create_backend() -> Box<dyn Backend> {
    #[cfg(target_os = "windows")]
    {
        Box::new(lws_win32::WindowBackendWin32::new())
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(lws_wayland::WindowBackendWayland::new())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        compile_error!("lws-example only supports Windows and Linux");
    }
}

fn main() {
    let context = PlatformContext::new();
    context
        .borrow()
        .init(create_backend())
        .expect("Failed to initialize platform context");

    let window = Window::new(&context);
    window.set_title("Hello LWS").expect("Failed to set title");
    window
        .set_background_color(lws_core::bitmap::Color::new(255, 0, 0, 255))
        .expect("Failed to set background color");
    window.set_visible(true).expect("Failed to show window");

    // Match C++ config.styles = Caption | CloseButton | MaximizeButton |
    // MinimizeButton | ResizableBorder
    window
        .set_styles(
            WindowStyle::Caption
                | WindowStyle::CloseButton
                | WindowStyle::MaximizeButton
                | WindowStyle::MinimizeButton
                | WindowStyle::ResizableBorder,
        )
        .expect("Failed to set window styles");

    // Match C++ config.clientSize = {800, 600} — set before create().
    let _ = window.request_placement(None, Some(LogicalSize::new(800, 600)));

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

    // Present initial bitmap with background color. The Wayland backend needs
    // explicit presentation to map the surface; the C++ backend does this
    // internally via backgroundColor.
    let metrics = window.get_client_area_metrics().expect("client area");
    let w = metrics.pixels.map_or(800, |p| p.x).max(1);
    let h = metrics.pixels.map_or(600, |p| p.y).max(1);
    let canvas = RasterCanvas::new(w, h);
    let red = Color::new(255, 0, 0, 255);
    let _ = canvas.clear(red);
    if let Some(bmp) = canvas.frame_bitmap() {
        let _ = window.present_bitmap(&bmp.data, bmp.width, bmp.height, bmp.stride);
    }

    // Run message loop until quit
    loop {
        match context.borrow().run_message_loop() {
            lws_platform::backend::LoopResult::Quit => break,
            lws_platform::backend::LoopResult::Failed => {
                eprintln!("Message loop failed");
                return;
            }
            lws_platform::backend::LoopResult::Continue => {}
        }
    }

    if window.destroy().is_err() {
        eprintln!("Failed to destroy window");
    }

    if context.borrow().shutdown().is_err() {
        eprintln!("Failed to shutdown platform context");
    }
}

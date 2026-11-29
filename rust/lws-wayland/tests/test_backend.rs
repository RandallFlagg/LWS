//! Tests for the Wayland window backend.
//!
//! These tests avoid calling `create_window` (which requires a live Wayland
//! compositor) and instead verify the backend's structural methods.

use lws_core::enums::BackendId;
use lws_core::window_types::{LogicalSize, PixelSize};
use lws_platform::backend::{Backend, LoopResult, MonitorInfo};
use lws_wayland::WindowBackendWayland;

#[test]
fn backend_id_is_wayland() {
    let backend = WindowBackendWayland::new();
    assert_eq!(backend.backend_id(), BackendId::Wayland);
}

#[test]
fn client_area_metrics_before_create() {
    let backend = WindowBackendWayland::new();
    let metrics = backend.get_client_area_metrics().unwrap();
    assert_eq!(metrics.logical, LogicalSize::new(800, 600));
    assert_eq!(metrics.pixels, Some(PixelSize::new(800, 600)));
}

#[test]
fn get_monitors_returns_primary() {
    let backend = WindowBackendWayland::new();
    let monitors = backend.get_monitors(false).unwrap();
    assert_eq!(monitors.len(), 1);
    assert_eq!(monitors[0].name, "wayland-0");
    assert!(monitors[0].is_primary);
    assert_eq!(monitors[0].logical_size, LogicalSize::new(1920, 1080));
    assert_eq!(monitors[0].pixel_size, PixelSize::new(1920, 1080));
    assert_eq!(monitors[0].scale, 1.0);
}

#[test]
fn request_show_state_succeeds() {
    let backend = WindowBackendWayland::new();
    assert!(
        backend
            .request_show_state(lws_core::window_show_state::WindowShowState::Restored)
            .is_ok()
    );
}

#[test]
fn request_placement_succeeds() {
    let backend = WindowBackendWayland::new();
    assert!(
        backend
            .request_placement(None, Some(LogicalSize::new(800, 600)))
            .is_ok()
    );
}

#[test]
fn run_message_loop_returns_failed_when_not_created() {
    let backend = WindowBackendWayland::new();
    assert_eq!(backend.run_message_loop(), LoopResult::Failed);
}

#[test]
fn process_messages_without_create_does_not_panic() {
    let backend = WindowBackendWayland::new();
    backend.process_messages();
}

#[test]
fn create_popup_returns_error_before_create() {
    let backend = WindowBackendWayland::new();
    let result = backend.create_popup(0, 0, 100, 100);
    assert!(result.is_err());
}

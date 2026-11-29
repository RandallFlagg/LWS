//! Backend abstraction trait.
//!
//! Defines the interface that Win32 and Wayland backends implement.
//! PlatformContext owns a Box<dyn Backend> and dispatches through it.

use std::fmt::Debug;

use lws_core::event::AnyEvent;
use lws_core::result::Result as LwsResult;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, PixelSize, Point};

/// LWS error type — mirrors the C++ `LWS::Result` enum used as an error.
pub type LwsError = lws_core::result::Result;

/// Result-returning variant for backend operations.
pub type BackendResult<T> = std::result::Result<T, LwsError>;

/// Message loop result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LoopResult {
    Quit,
    Continue,
    Failed,
}

/// Platform backend trait. Each backend (Win32, Wayland) implements this.
pub trait Backend: Debug {
    /// Returns the backend ID.
    fn backend_id(&self) -> lws_core::enums::BackendId;

    /// Create a native window. Returns Ok(()) on success.
    fn create_window(&self) -> BackendResult<()>;

    /// Destroy the native window.
    fn destroy_window(&self);

    /// Pump the native message loop until quit or timeout.
    /// Returns LoopResult::Quit when RequestQuit was called.
    fn run_message_loop(&self) -> LoopResult;

    /// Process pending native messages without blocking.
    fn process_messages(&self);

    /// Get client-area metrics (logical + optional pixels).
    fn get_client_area_metrics(&self) -> BackendResult<ClientAreaMetrics>;

    /// Request window placement (position and/or client size).
    fn request_placement(
        &self,
        position: Option<Point>,
        client_size: Option<LogicalSize>,
    ) -> BackendResult<()>;

    /// Get monitor information.
    fn get_monitors(&self, allow_refresh: bool) -> BackendResult<Vec<MonitorInfo>>;

    /// Request show state change.
    fn request_show_state(
        &self,
        state: lws_core::window_show_state::WindowShowState,
    ) -> BackendResult<()>;

    /// Present a bitmap to the window.
    fn present_bitmap(
        &self,
        buffer: &[u8],
        width: u32,
        height: u32,
        stride: u32,
    ) -> BackendResult<()>;

    /// Create a popup surface for dropdowns, context menus, and submenus.
    /// Returns NotSupported if the backend does not support popups.
    fn create_popup(
        &self,
        _parent_x: i32,
        _parent_y: i32,
        _width: i32,
        _height: i32,
    ) -> BackendResult<()> {
        Err(LwsError::NotSupported)
    }
}

/// Monitor information returned by the backend.
#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    pub name: String,
    pub logical_size: LogicalSize,
    pub pixel_size: PixelSize,
    pub scale: f64,
    pub is_primary: bool,
}

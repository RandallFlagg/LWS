//! Wayland cursor backend — cursor surfaces, wl_cursor.

use lws_core::input::CursorShape;
use lws_core::result::Result as LwsResult;

/// Wayland cursor backend.
pub struct CursorBackendWayland {}

impl CursorBackendWayland {
    pub fn new() -> Self {
        Self {}
    }

    pub fn set_cursor_shape(&self, _shape: CursorShape) -> LwsResult<()> {
        Ok(())
    }
}

impl Default for CursorBackendWayland {
    fn default() -> Self {
        Self::new()
    }
}

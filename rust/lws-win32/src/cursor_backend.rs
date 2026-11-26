//! Win32 cursor backend — cursor shapes, native HCURSOR.

use lws_core::input::CursorShape;
use lws_core::result::Result as LwsError;

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Win32 cursor backend.
#[derive(Debug)]
pub struct CursorBackendWin32 {}

impl CursorBackendWin32 {
    pub fn new() -> Self {
        Self {}
    }

    /// Set the cursor shape for the given window.
    pub fn set_cursor_shape(&self, _shape: CursorShape) -> LwsResult<()> {
        Ok(())
    }
}

impl Default for CursorBackendWin32 {
    fn default() -> Self {
        Self::new()
    }
}

//! Win32 window extensions — typed native handles, DPI awareness.

use lws_core::result::Result as LwsResult;

use windows::Win32::Foundation::HWND;

/// Win32 typed native handle for a window.
pub struct Hwnd(pub HWND);

/// Get the HWND for a window (backend-specific — caller must know it's Win32).
pub fn hwnd_from_backend(_hwnd: HWND) -> Hwnd {
    Hwnd(_hwnd)
}

/// Win32 window extensions — DPI, styles, etc.
pub struct WindowExtensionsWin32 {}

impl WindowExtensionsWin32 {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_dpi(&self, _hwnd: HWND) -> LwsResult<u32> {
        Ok(96)
    }
}

impl Default for WindowExtensionsWin32 {
    fn default() -> Self {
        Self::new()
    }
}

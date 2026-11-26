//! Win32 notification icon group — Shell_NotifyIcon, tray icons.

use lws_core::result::Result as LwsError;

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Win32 notification icon group backend.
#[derive(Debug)]
pub struct NotificationIconGroupWin32 {}

impl NotificationIconGroupWin32 {
    pub fn new() -> Self {
        Self {}
    }

    pub fn add_icon(&self, _id: u64, _hwnd: windows::Win32::Foundation::HWND) -> LwsResult<()> {
        Ok(())
    }

    pub fn remove_icon(&self, _id: u64) -> LwsResult<()> {
        Ok(())
    }
}

impl Default for NotificationIconGroupWin32 {
    fn default() -> Self {
        Self::new()
    }
}

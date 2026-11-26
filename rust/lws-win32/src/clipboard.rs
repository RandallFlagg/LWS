//! Win32 clipboard — CF_UNICODETEXT, OpenClipboard, etc.

use lws_core::result::Result as LwsError;

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Win32 clipboard backend.
#[derive(Debug)]
pub struct ClipboardWin32 {}

impl ClipboardWin32 {
    pub fn new() -> Self {
        Self {}
    }

    pub fn set_text(&self, _text: &str) -> LwsResult<()> {
        Ok(())
    }

    pub fn get_text(&self) -> LwsResult<Option<String>> {
        Ok(None)
    }
}

impl Default for ClipboardWin32 {
    fn default() -> Self {
        Self::new()
    }
}

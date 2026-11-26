//! Win32 text clipboard — CF_UNICODETEXT handling.

use lws_core::result::Result as LwsResult;

/// Win32 text clipboard backend.
pub struct TextClipboardWin32 {}

impl TextClipboardWin32 {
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

impl Default for TextClipboardWin32 {
    fn default() -> Self {
        Self::new()
    }
}

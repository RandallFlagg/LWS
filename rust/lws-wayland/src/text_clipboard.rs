//! Wayland text clipboard — data device, wl_data_source text.

use lws_core::result::Result as LwsResult;

/// Wayland text clipboard backend.
pub struct TextClipboardWayland {}

impl TextClipboardWayland {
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

impl Default for TextClipboardWayland {
    fn default() -> Self {
        Self::new()
    }
}

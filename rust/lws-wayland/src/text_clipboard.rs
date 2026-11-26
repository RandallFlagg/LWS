//! Wayland text clipboard — data device, wl_data_source text.

use lws_core::result::Result as LwsError;

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Wayland text clipboard backend.
#[derive(Debug)]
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

//! Wayland file dialog — xdg_toplevel, portal (xdg-desktop-portal).

use lws_core::result::Result as LwsError;

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Wayland file dialog backend.
#[derive(Debug)]
pub struct FileDialogWayland {}

impl FileDialogWayland {
    pub fn new() -> Self {
        Self {}
    }

    pub fn open_file(&self) -> LwsResult<Option<std::path::PathBuf>> {
        Ok(None)
    }

    pub fn save_file(&self) -> LwsResult<Option<std::path::PathBuf>> {
        Ok(None)
    }
}

impl Default for FileDialogWayland {
    fn default() -> Self {
        Self::new()
    }
}

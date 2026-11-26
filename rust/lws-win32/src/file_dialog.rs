//! Win32 file dialog — GetOpenFileName / GetSaveFileName.

use lws_core::result::Result as LwsError;

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Win32 file dialog backend.
#[derive(Debug)]
pub struct FileDialogWin32 {}

impl FileDialogWin32 {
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

impl Default for FileDialogWin32 {
    fn default() -> Self {
        Self::new()
    }
}

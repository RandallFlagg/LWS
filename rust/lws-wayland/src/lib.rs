//! Wayland backend lib — module declarations and public re-exports.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod clipboard;
pub mod cursor_backend;
pub mod file_dialog;
pub mod platform_dispatch;
pub mod text_clipboard;
pub mod window_backend;

pub use clipboard::ClipboardWayland;
pub use cursor_backend::CursorBackendWayland;
pub use file_dialog::FileDialogWayland;
pub use platform_dispatch::PlatformDispatchWayland;
pub use text_clipboard::TextClipboardWayland;
pub use window_backend::WindowBackendWayland;

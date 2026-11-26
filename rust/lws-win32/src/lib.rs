//! Win32 backend for LWS using the `windows` crate FFI.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod clipboard;
pub mod cursor_backend;
pub mod file_dialog;
pub mod notification_icon_group;
pub mod platform_dispatch;
pub mod text_clipboard;
pub mod window_backend;
pub mod window_extensions;

pub use clipboard::ClipboardWin32;
pub use cursor_backend::CursorBackendWin32;
pub use file_dialog::FileDialogWin32;
pub use notification_icon_group::NotificationIconGroupWin32;
pub use platform_dispatch::PlatformDispatchWin32;
pub use text_clipboard::TextClipboardWin32;
pub use window_backend::{Hwnd, WindowBackendWin32};
pub use window_extensions::{hwnd_from_backend, WindowExtensionsWin32};

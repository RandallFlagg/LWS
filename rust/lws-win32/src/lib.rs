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

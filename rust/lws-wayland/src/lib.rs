//! Wayland backend for LWS using `wayland-client` FFI.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod clipboard;
pub mod cursor_backend;
pub mod file_dialog;
pub mod platform_dispatch;
pub mod text_clipboard;
pub mod window_backend;

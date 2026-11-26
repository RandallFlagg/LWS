//! Pure Rust types for LWS: `Result`, `WindowConfig`, geometry, input enums.
//! No backend dependency — this crate compiles on any platform.

#![warn(missing_docs)]
#![warn(clippy::all)]

// Re-exported public types.
pub mod bitmap;
pub mod enums;
pub mod event;
pub mod input;
pub mod result;
pub mod string_defs;
pub mod window_config;
pub mod window_show_state;
pub mod window_types;

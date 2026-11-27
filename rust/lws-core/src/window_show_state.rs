//! `WindowShowState` enum.
//!
//! Mirrors the C++ `LWS::WindowShowState`.

/// Show state for a top-level window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum WindowShowState {
    #[default]
    Restored,
    Minimized,
    Maximized,
    Fullscreen,
    Show,
    Hide,
}

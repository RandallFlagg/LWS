//! Theme — colors and styling for controls.
//!
//! Mirrors the C++ `LWSUI::Theme`.

use lws_core::bitmap::Color;

/// Theme preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum ThemePreset {
    #[default]
    Light,
    Dark,
    Warm,
}

/// Theme colors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub foreground: Color,
    pub muted: Color,
    pub border: Color,
}

impl Theme {
    pub fn light() -> Self {
        Self {
            background: Color::new(255, 255, 255, 255),
            surface: Color::new(240, 240, 240, 255),
            foreground: Color::new(0, 0, 0, 255),
            muted: Color::new(128, 128, 128, 255),
            border: Color::new(200, 200, 200, 255),
        }
    }

    pub fn dark() -> Self {
        Self {
            background: Color::new(32, 32, 32, 255),
            surface: Color::new(48, 48, 48, 255),
            foreground: Color::new(240, 240, 240, 255),
            muted: Color::new(128, 128, 128, 255),
            border: Color::new(80, 80, 80, 255),
        }
    }

    pub fn warm() -> Self {
        Self {
            background: Color::new(255, 248, 240, 255),
            surface: Color::new(255, 240, 220, 255),
            foreground: Color::new(80, 40, 0, 255),
            muted: Color::new(160, 120, 80, 255),
            border: Color::new(220, 180, 140, 255),
        }
    }

    pub fn default_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::Light => Self::light(),
            ThemePreset::Dark => Self::dark(),
            ThemePreset::Warm => Self::warm(),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

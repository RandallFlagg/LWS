//! Bitmap, color, window icon, and cursor types.
//!
//! Replaces `LLUtils::Color` and `LLUtils::Buffer` usage in the C++ headers.

/// RGBA color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Pixel buffer with row stride.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BitmapBuffer {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
}

impl BitmapBuffer {
    pub fn new(data: Vec<u8>, width: u32, height: u32, stride: u32) -> Self {
        Self {
            data,
            width,
            height,
            stride,
        }
    }
}

/// Immutable copied icon pixels with no context or native-handle affinity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct WindowIcon {
    pub buffer: BitmapBuffer,
}

/// Immutable logical cursor data with no context or native-handle affinity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Cursor {
    pub shape: crate::input::CursorShape,
    pub buffer: Option<BitmapBuffer>,
    pub hotspot: crate::window_types::Point,
}

impl Cursor {
    pub fn from_shape(shape: crate::input::CursorShape) -> Self {
        Self {
            shape,
            buffer: None,
            hotspot: crate::window_types::Point::default(),
        }
    }
}

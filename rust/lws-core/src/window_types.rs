//! Geometry types: `Point`, `Rect`, `LogicalSize`, `PixelSize`, `ContentScale`, `ClientAreaMetrics`.
//!
//! Replaces `LLUtils::PointI32`, `LLUtils::RectI32`, and the C++ `LWS::WindowTypes` geometry.

use std::result::Result as StdResult;

/// A point with integer coordinates in logical units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A rectangle with integer coordinates and dimensions in logical units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct Rect {
    pub origin: Point,
    pub size: LogicalSize,
}

impl Rect {
    pub const fn new(origin: Point, size: LogicalSize) -> Self {
        Self { origin, size }
    }
}

/// Layout dimensions in 96-DPI units on Win32 or surface coordinates on Wayland.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct LogicalSize {
    pub x: i32,
    pub y: i32,
}

impl LogicalSize {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Raster dimensions in pixels, used to size render targets and presentation buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct PixelSize {
    pub x: i32,
    pub y: i32,
}

impl PixelSize {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Effective pixels per logical unit on each axis.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct ContentScale {
    pub x: f64,
    pub y: f64,
}

impl Default for ContentScale {
    fn default() -> Self {
        Self { x: 1.0, y: 1.0 }
    }
}

/// Client-area dimensions excluding title bars, borders, and other decorations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ClientAreaMetrics {
    /// Client-area dimensions in logical layout units.
    pub logical: LogicalSize,
    /// Exact rendering dimensions, absent when native metrics are unavailable.
    pub pixels: Option<PixelSize>,
}

impl ClientAreaMetrics {
    /// Effective pixels per logical unit on each axis, derived from this pair.
    ///
    /// Returns `None` when pixels are absent or either logical dimension is zero.
    #[must_use]
    pub const fn scale(&self) -> Option<ContentScale> {
        if let Some(pixels) = self.pixels {
            if self.logical.x != 0 && self.logical.y != 0 {
                return Some(ContentScale {
                    x: pixels.x as f64 / self.logical.x as f64,
                    y: pixels.y as f64 / self.logical.y as f64,
                });
            }
        }
        None
    }
}

/// Result-returning variant of [`ClientAreaMetrics`].
pub type ClientAreaMetricsResult = StdResult<ClientAreaMetrics, crate::result::Result>;

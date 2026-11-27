//! Canvas rendering — Win32 D2D and Wayland backends.

use lws_core::bitmap::{BitmapBuffer, Color};
use lws_core::result::Result as LwsResult;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Font specification for text measurement and rendering.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FontSpec {
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
}

/// Font role for theming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum FontRole {
    #[default]
    Body,
    Heading,
    Small,
}

/// Canvas rendering trait.
pub trait Canvas {
    /// Begin a frame.
    fn begin_frame(&self) -> LwsResult;

    /// End a frame and present.
    fn end_frame(&self) -> LwsResult;

    /// Clear the canvas with a color.
    fn clear(&self, color: Color) -> LwsResult;

    /// Draw a rectangle outline.
    fn draw_rect(&self, rect: Rect, color: Color, stroke_width: f64) -> LwsResult;

    /// Fill a rectangle.
    fn fill_rect(&self, rect: Rect, color: Color) -> LwsResult;

    /// Fill a circle.
    fn fill_circle(&self, center: Point, radius: f64, color: Color) -> LwsResult;

    /// Stroke a circle outline.
    fn stroke_circle(
        &self,
        center: Point,
        radius: f64,
        stroke_width: f64,
        color: Color,
    ) -> LwsResult;

    /// Draw text.
    fn draw_text(&self, text: &str, position: Point, color: Color, size: f64) -> LwsResult;

    /// Draw wrapped text within a width, returning the height used.
    fn draw_text_wrapped(
        &self,
        _text: &str,
        _position: Point,
        _width: f64,
        _color: Color,
        _size: f64,
    ) -> f64 {
        0.0
    }

    /// Measure text height when wrapped to a width.
    fn measure_text_height(&self, _text: &str, _width: f64, _size: f64) -> f64 {
        0.0
    }

    /// Draw a bitmap buffer.
    fn draw_bitmap(&self, buffer: &BitmapBuffer, position: Point) -> LwsResult;

    /// Returns the canvas size.
    fn size(&self) -> LogicalSize;
}

/// Null canvas — no-op implementation for headless/testing.
pub struct NullCanvas {
    size: LogicalSize,
}

impl NullCanvas {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            size: LogicalSize::new(width, height),
        }
    }
}

impl Canvas for NullCanvas {
    fn begin_frame(&self) -> LwsResult {
        LwsResult::Success
    }

    fn end_frame(&self) -> LwsResult {
        LwsResult::Success
    }

    fn clear(&self, _color: Color) -> LwsResult {
        LwsResult::Success
    }

    fn draw_rect(&self, _rect: Rect, _color: Color, _stroke_width: f64) -> LwsResult {
        LwsResult::Success
    }

    fn fill_rect(&self, _rect: Rect, _color: Color) -> LwsResult {
        LwsResult::Success
    }

    fn fill_circle(&self, _center: Point, _radius: f64, _color: Color) -> LwsResult {
        LwsResult::Success
    }

    fn stroke_circle(
        &self,
        _center: Point,
        _radius: f64,
        _stroke_width: f64,
        _color: Color,
    ) -> LwsResult {
        LwsResult::Success
    }

    fn draw_text(&self, _text: &str, _position: Point, _color: Color, _size: f64) -> LwsResult {
        LwsResult::Success
    }

    fn draw_text_wrapped(
        &self,
        _text: &str,
        _position: Point,
        _width: f64,
        _color: Color,
        _size: f64,
    ) -> f64 {
        0.0
    }

    fn measure_text_height(&self, _text: &str, _width: f64, _size: f64) -> f64 {
        0.0
    }

    fn draw_bitmap(&self, _buffer: &BitmapBuffer, _position: Point) -> LwsResult {
        LwsResult::Success
    }

    fn size(&self) -> LogicalSize {
        self.size
    }
}

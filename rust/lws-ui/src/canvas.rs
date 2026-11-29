//! Canvas rendering — Win32 D2D and Wayland backends.
//!
//! Text rendering uses the `fontdue` crate for TrueType glyph rasterization,
//! with an embedded Liberation Sans font.

use fontdue::Font;
use lws_core::bitmap::{BitmapBuffer, Color};
use lws_core::result::Result as LwsResult;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Embedded Liberation Sans Regular font (public domain / SIL OFL).
const FONT_BYTES: &[u8] = include_bytes!("fonts/LiberationSans-Regular.ttf");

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
        text: &str,
        position: Point,
        width: f64,
        color: Color,
        size: f64,
    ) -> f64;

    /// Measure text height when wrapped to a width.
    fn measure_text_height(&self, text: &str, width: f64, size: f64) -> f64;

    /// Draw a bitmap buffer.
    fn draw_bitmap(&self, buffer: &BitmapBuffer, position: Point) -> LwsResult;

    /// Returns the finished frame as a bitmap, if this canvas rasterizes one.
    /// Used by the host to hand pixels to the platform backend.
    fn frame_bitmap(&self) -> Option<BitmapBuffer> {
        None
    }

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

/// Software raster canvas — draws into an RGBA buffer and hands it to the
/// platform backend for presentation.
///
/// Includes a built-in Liberation Sans font (via `fontdue`) for text rendering.
pub struct RasterCanvas {
    width: i32,
    height: i32,
    font: Font,
    buffer: std::cell::RefCell<Vec<u8>>,
}

impl RasterCanvas {
    pub fn new(width: i32, height: i32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let font = Font::from_bytes(FONT_BYTES.to_vec(), fontdue::FontSettings::default())
            .expect("embedded Liberation Sans font should load");
        Self {
            width: w,
            height: h,
            font,
            buffer: std::cell::RefCell::new(vec![0u8; (w as usize) * (h as usize) * 4]),
        }
    }

    fn blend(&self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let mut buf = self.buffer.borrow_mut();
        let i = ((y as usize) * (self.width as usize) + x as usize) * 4;
        let a = color.a as u32;
        if a == 255 {
            // Argb8888 little-endian: bytes B, G, R, A
            buf[i] = color.b;
            buf[i + 1] = color.g;
            buf[i + 2] = color.r;
            buf[i + 3] = 255;
            return;
        }
        let ia = 255 - a;
        buf[i] = ((color.b as u32 * a + buf[i] as u32 * ia) / 255) as u8;
        buf[i + 1] = ((color.g as u32 * a + buf[i + 1] as u32 * ia) / 255) as u8;
        buf[i + 2] = ((color.r as u32 * a + buf[i + 2] as u32 * ia) / 255) as u8;
        buf[i + 3] = 255;
    }
}

impl Canvas for RasterCanvas {
    fn begin_frame(&self) -> LwsResult {
        LwsResult::Success
    }

    fn end_frame(&self) -> LwsResult {
        LwsResult::Success
    }

    fn clear(&self, color: Color) -> LwsResult {
        let mut buf = self.buffer.borrow_mut();
        for px in buf.chunks_exact_mut(4) {
            px[0] = color.b;
            px[1] = color.g;
            px[2] = color.r;
            px[3] = 255;
        }
        LwsResult::Success
    }

    fn draw_rect(&self, rect: Rect, color: Color, stroke_width: f64) -> LwsResult {
        let t = stroke_width.max(1.0).round() as i32;
        let (x, y) = (rect.origin.x, rect.origin.y);
        let (w, h) = (rect.size.x, rect.size.y);
        for th in 0..t {
            for px in x..(x + w) {
                self.blend(px, y + th, color);
                self.blend(px, y + h - 1 - th, color);
            }
            for py in y..(y + h) {
                self.blend(x + th, py, color);
                self.blend(x + w - 1 - th, py, color);
            }
        }
        LwsResult::Success
    }

    fn fill_rect(&self, rect: Rect, color: Color) -> LwsResult {
        let (x, y) = (rect.origin.x, rect.origin.y);
        let (w, h) = (rect.size.x, rect.size.y);
        for py in y..(y + h) {
            for px in x..(x + w) {
                self.blend(px, py, color);
            }
        }
        LwsResult::Success
    }

    fn fill_circle(&self, center: Point, radius: f64, color: Color) -> LwsResult {
        let r = radius.max(0.0);
        let r2 = r * r;
        let cx = center.x as f64;
        let cy = center.y as f64;
        let x0 = (cx - r).floor() as i32;
        let x1 = (cx + r).ceil() as i32;
        let y0 = (cy - r).floor() as i32;
        let y1 = (cy + r).ceil() as i32;
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = px as f64 + 0.5 - cx;
                let dy = py as f64 + 0.5 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.blend(px, py, color);
                }
            }
        }
        LwsResult::Success
    }

    fn stroke_circle(
        &self,
        center: Point,
        radius: f64,
        stroke_width: f64,
        color: Color,
    ) -> LwsResult {
        let r_out = radius.max(0.0);
        let r_in = (radius - stroke_width.max(0.0)).max(0.0);
        let (o2, i2) = (r_out * r_out, r_in * r_in);
        let cx = center.x as f64;
        let cy = center.y as f64;
        let x0 = (cx - r_out).floor() as i32;
        let x1 = (cx + r_out).ceil() as i32;
        let y0 = (cy - r_out).floor() as i32;
        let y1 = (cy + r_out).ceil() as i32;
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = px as f64 + 0.5 - cx;
                let dy = py as f64 + 0.5 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 <= o2 && d2 >= i2 {
                    self.blend(px, py, color);
                }
            }
        }
        LwsResult::Success
    }

    fn draw_text(&self, text: &str, position: Point, color: Color, size: f64) -> LwsResult {
        let mut x = position.x;
        let px_size = size.max(1.0) as f32;
        for ch in text.chars() {
            if ch == '\n' {
                x = position.x;
                continue;
            }
            let (metrics, bitmap) = self.font.rasterize(ch, px_size);
            let advance = metrics.advance_width as i32;
            for gy in 0..metrics.height as i32 {
                for gx in 0..metrics.width as i32 {
                    let alpha = bitmap[(gy * metrics.width as i32 + gx) as usize] as u8;
                    if alpha > 0 {
                        let glyph_color = Color::new(color.r, color.g, color.b, alpha);
                        self.blend(x + gx, position.y + gy, glyph_color);
                    }
                }
            }
            x += advance;
        }
        LwsResult::Success
    }

    fn draw_text_wrapped(
        &self,
        text: &str,
        position: Point,
        width: f64,
        color: Color,
        size: f64,
    ) -> f64 {
        let px_size = size.max(1.0) as f32;
        let max_width = width as i32;
        let mut x = position.x;
        let mut y = position.y;
        let mut line_height = px_size as i32;
        for line in text.split('\n') {
            x = position.x;
            for word in line.split_whitespace() {
                let word_width: i32 = word
                    .chars()
                    .map(|c| self.font.rasterize(c, px_size).0.advance_width as i32)
                    .sum();
                if x - position.x + word_width > max_width && x != position.x {
                    y += line_height;
                    x = position.x;
                }
                if word_width > 0 {
                    let _ = self.draw_text(word, Point::new(x, y), color, size);
                    let space = self.font.rasterize(' ', px_size).0.advance_width as i32;
                    x += word_width + space;
                }
            }
            line_height = self.font.rasterize('A', px_size).0.height as i32;
            y += line_height;
        }
        (y - position.y) as f64
    }

    fn measure_text_height(&self, text: &str, width: f64, size: f64) -> f64 {
        self.draw_text_wrapped(
            text,
            Point::new(0, 0),
            width,
            Color::new(0, 0, 0, 255),
            size,
        )
    }

    fn draw_bitmap(&self, buffer: &BitmapBuffer, position: Point) -> LwsResult {
        for y in 0..buffer.height as i32 {
            for x in 0..buffer.width as i32 {
                let i = (y as usize * buffer.stride as usize) + (x as usize * 4);
                if i + 3 >= buffer.data.len() {
                    continue;
                }
                let c = Color::new(
                    buffer.data[i + 2],
                    buffer.data[i + 1],
                    buffer.data[i],
                    buffer.data[i + 3],
                );
                self.blend(position.x as i32 + x, position.y as i32 + y, c);
            }
        }
        LwsResult::Success
    }

    fn frame_bitmap(&self) -> Option<BitmapBuffer> {
        Some(BitmapBuffer::new(
            self.buffer.borrow().clone(),
            self.width as u32,
            self.height as u32,
            (self.width * 4) as u32,
        ))
    }

    fn size(&self) -> LogicalSize {
        LogicalSize::new(self.width, self.height)
    }
}

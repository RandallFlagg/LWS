//! Image control — displays a bitmap at a fixed size.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::{BitmapBuffer, Color};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Image — displays bitmap pixel data at a configurable size.
pub struct Image {
    pub base: BaseControl,
    pub bitmap: Option<BitmapBuffer>,
}

impl Image {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(32, 32),
            bitmap: None,
        }
    }

    pub fn set_bitmap(&mut self, bitmap: BitmapBuffer) {
        self.base.width = bitmap.width as i32;
        self.base.height = bitmap.height as i32;
        self.bitmap = Some(bitmap);
    }

    pub fn bitmap(&self) -> Option<&BitmapBuffer> {
        self.bitmap.as_ref()
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for Image {
    fn desired_size(&self) -> LogicalSize {
        if let Some(ref b) = self.bitmap {
            LogicalSize::new(b.width as i32, b.height as i32)
        } else {
            LogicalSize::new(0, 0)
        }
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(0, 0)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, _event: &AnyEvent) -> EventResponse {
        EventResponse::Unhandled
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let rect = Rect::new(
            Point::new(self.base.x, self.base.y),
            LogicalSize::new(self.base.width, self.base.height),
        );
        let bg = Color::new(240, 240, 240, 255);
        let border = Color::new(128, 128, 128, 255);
        let _ = canvas.fill_rect(rect, bg);
        let _ = canvas.draw_rect(rect, border, 1.0);
        if let Some(ref bmp) = self.bitmap {
            let w = bmp.width as i32;
            let h = bmp.height as i32;
            let stride = bmp.stride as usize;
            let cx = self.base.x;
            let cy = self.base.y;
            for dy in 0..h {
                for dx in 0..w {
                    let offset = (dy as usize) * stride + (dx as usize) * 4;
                    if offset + 3 < bmp.data.len() {
                        let r = bmp.data[offset + 2]; // BMP stores BGR, convert to RGB
                        let g = bmp.data[offset + 1];
                        let b = bmp.data[offset];
                        let a = bmp.data[offset + 3];
                        let px = cx + dx;
                        let py = cy + dy;
                        let _ = canvas.fill_rect(
                            Rect::new(Point::new(px, py), LogicalSize::new(1, 1)),
                            Color::new(r, g, b, a),
                        );
                    }
                }
            }
        }
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
    }

    fn is_visible(&self) -> bool {
        self.base.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
    }
}

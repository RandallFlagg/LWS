//! Viewport — a fixed-size container that clips its content to a given rect.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Viewport — a fixed-size window into content, with optional border.
pub struct Viewport {
    pub base: BaseControl,
    pub content_height: i32,
    pub border: bool,
}

impl Viewport {
    pub fn new(content_height: i32) -> Self {
        Self {
            base: BaseControl::new(200, content_height),
            content_height,
            border: true,
        }
    }

    pub fn set_content_height(&mut self, height: i32) {
        self.content_height = height;
        self.base.height = height;
    }

    pub fn set_border(&mut self, enabled: bool) {
        self.border = enabled;
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new(200)
    }
}

impl Control for Viewport {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.content_height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 40)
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
            LogicalSize::new(self.base.width, self.content_height),
        );
        let _ = canvas.fill_rect(rect, Color::new(250, 250, 250, 255));
        if self.border {
            let _ = canvas.draw_rect(rect, Color::new(160, 160, 160, 255), 1.0);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_content_height() {
        let viewport = Viewport::new(300);
        assert_eq!(viewport.content_height, 300);
    }

    #[test]
    fn viewport_set_content_height() {
        let mut viewport = Viewport::new(200);
        viewport.set_content_height(400);
        assert_eq!(viewport.content_height, 400);
    }
}

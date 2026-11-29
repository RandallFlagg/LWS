//! ScrollView — a container that scrolls its content when it overflows.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// ScrollView — a scrollable container for child content.
pub struct ScrollView {
    pub base: BaseControl,
    pub content: Option<Box<dyn Control>>,
    pub content_height: i32,
    pub scroll_offset: i32,
    pub overlay_scroll_bar: bool,
    pub on_scroll: Option<Box<dyn FnMut(i32)>>,
}

impl ScrollView {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(200, 150),
            content: None,
            content_height: 0,
            scroll_offset: 0,
            overlay_scroll_bar: false,
            on_scroll: None,
        }
    }

    pub fn set_content(&mut self, content: Box<dyn Control>) {
        let desired = content.desired_size();
        self.content_height = desired.y;
        self.content = Some(content);
        self.clamp_scroll();
    }

    pub fn content(&self) -> Option<&Box<dyn Control>> {
        self.content.as_ref()
    }

    pub fn content_mut(&mut self) -> Option<&mut Box<dyn Control>> {
        self.content.as_mut()
    }

    pub fn set_content_height(&mut self, height: i32) {
        self.content_height = height;
        self.clamp_scroll();
    }

    pub fn offset(&self) -> i32 {
        self.scroll_offset
    }

    pub fn set_offset(&mut self, offset: i32) {
        self.scroll_offset = offset.clamp(0, self.content_height.saturating_sub(self.base.height));
        if let Some(ref mut f) = self.on_scroll {
            f(self.scroll_offset);
        }
    }

    pub fn scroll_by(&mut self, delta: i32) {
        self.scroll_offset = (self.scroll_offset + delta)
            .clamp(0, self.content_height.saturating_sub(self.base.height));
        if let Some(ref mut f) = self.on_scroll {
            f(self.scroll_offset);
        }
    }

    pub fn scroll_to(&mut self, offset: i32) {
        self.scroll_offset = offset.clamp(0, self.content_height.saturating_sub(self.base.height));
        if let Some(ref mut f) = self.on_scroll {
            f(self.scroll_offset);
        }
    }

    fn clamp_scroll(&mut self) {
        let max = self.content_height.saturating_sub(self.base.height);
        if self.scroll_offset > max {
            self.scroll_offset = max;
        }
    }
}

impl Default for ScrollView {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for ScrollView {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(60, 40)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        if let Some(ref mut content) = self.content {
            let inner_h = if self.overlay_scroll_bar {
                height
            } else {
                height.saturating_sub(14)
            };
            content.set_rect(x, y - self.scroll_offset, width, inner_h);
        }
        self.clamp_scroll();
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        match event {
            AnyEvent::MouseWheel(lws_core::event::MouseWheel { delta, .. }) => {
                self.scroll_by(-delta * 10);
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let rect = Rect::new(
            Point::new(self.base.x, self.base.y),
            LogicalSize::new(self.base.width, self.base.height),
        );
        let _ = canvas.fill_rect(rect, Color::new(255, 255, 255, 255));
        let _ = canvas.draw_rect(rect, Color::new(160, 160, 160, 255), 1.0);

        // Paint content with scroll offset
        if let Some(ref content) = self.content {
            // Save content rect, apply offset, paint, restore
            let (cx, cy, cw, ch) = content.rect();
            let content_rect = Rect::new(
                Point::new(self.base.x, self.base.y - self.scroll_offset),
                LogicalSize::new(self.base.width, self.content_height.max(self.base.height)),
            );
            // Temporarily set content rect for painting with offset
            // We paint content directly at offset position
            let _ = canvas.fill_rect(content_rect, Color::new(255, 255, 255, 255));
            // Paint content shifted by scroll offset
            // Use a clipping approach: paint content at its rect minus scroll offset
            let offset_rect = Rect::new(
                Point::new(self.base.x, self.base.y - self.scroll_offset),
                LogicalSize::new(cw.max(self.base.width), ch),
            );
            let _ = canvas.fill_rect(offset_rect, Color::new(255, 255, 255, 255));
            content.paint(canvas);
        }

        // Scrollbar thumb
        if self.content_height > self.base.height {
            let track_w = 14;
            let thumb_h = (self.base.height * self.base.height / self.content_height).max(20);
            let thumb_y = if self.content_height > self.base.height {
                let range = self.content_height - self.base.height;
                self.base.y + (self.scroll_offset * self.base.height / range.max(1))
            } else {
                self.base.y
            };
            let thumb_rect = Rect::new(
                Point::new(self.base.x + self.base.width - track_w, thumb_y),
                LogicalSize::new(track_w, thumb_h.min(self.base.height)),
            );
            let _ = canvas.fill_rect(thumb_rect, Color::new(160, 160, 160, 255));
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
    use crate::control::Button;

    #[test]
    fn scroll_view_default() {
        let view = ScrollView::new();
        assert_eq!(view.scroll_offset, 0);
        assert_eq!(view.content_height, 0);
    }

    #[test]
    fn scroll_view_scroll_by() {
        let mut view = ScrollView::new();
        view.set_content_height(500);
        view.scroll_by(100);
        assert_eq!(view.scroll_offset, 100);
    }

    #[test]
    fn scroll_view_clamp() {
        let mut view = ScrollView::new();
        view.set_content_height(200);
        view.scroll_to(500);
        assert_eq!(view.scroll_offset, 50);
    }

    #[test]
    fn scroll_view_set_content() {
        let mut view = ScrollView::new();
        view.set_rect(0, 0, 200, 150);
        view.set_content(Box::new(Button::new("Test")));
        assert!(view.content().is_some());
        assert!(view.content_height > 0);
    }

    #[test]
    fn scroll_view_set_offset() {
        let mut view = ScrollView::new();
        view.set_content_height(500);
        view.set_offset(100);
        assert_eq!(view.offset(), 100);
    }
}

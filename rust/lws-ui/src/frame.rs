//! Frame — a titled container with a header label and a body control.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use crate::label::Label;
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Frame — a container with a title bar and a single body control.
pub struct Frame {
    pub base: BaseControl,
    pub title: Label,
    pub body: Box<dyn Control>,
    pub title_height: i32,
}

impl Frame {
    pub fn new(body: Box<dyn Control>, title: &str) -> Self {
        let mut title_label = Label::new(title);
        title_label.set_rect(0, 0, 200, 24);
        Self {
            base: BaseControl::new(200, 200),
            title: title_label,
            body,
            title_height: 24,
        }
    }

    pub fn set_title(&mut self, title: &str) {
        self.title.set_text(title);
    }

    pub fn title(&self) -> &str {
        self.title.text()
    }
}

impl Control for Frame {
    fn desired_size(&self) -> LogicalSize {
        let body_desired = self.body.desired_size();
        let title_desired = self.title.desired_size();
        LogicalSize::new(
            body_desired.x.max(title_desired.x).max(self.base.width),
            self.title_height + body_desired.y.max(self.base.height - self.title_height),
        )
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 40)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        let inner_h = height.saturating_sub(self.title_height);
        self.title
            .set_rect(x + 10, y + 8, width.saturating_sub(20), self.title_height);
        self.body.set_rect(
            x + 10,
            y + self.title_height + 16,
            width.saturating_sub(20),
            inner_h.saturating_sub(26),
        );
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        if self.body.handle_event(event) == EventResponse::Handled {
            return EventResponse::Handled;
        }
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
        let surface = Color::new(240, 240, 240, 255);
        let _ = canvas.fill_rect(rect, surface);
        self.title.paint(canvas);
        self.body.paint(canvas);
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
        self.body.set_enabled(enabled);
    }

    fn is_visible(&self) -> bool {
        self.base.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
        self.title.set_visible(visible);
        self.body.set_visible(visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Button;

    #[test]
    fn frame_has_title_and_body() {
        let frame = Frame::new(Box::new(Button::new("OK")), "Test Frame");
        assert_eq!(frame.title(), "Test Frame");
    }

    #[test]
    fn frame_set_title() {
        let mut frame = Frame::new(Box::new(Button::new("OK")), "Old");
        frame.set_title("New");
        assert_eq!(frame.title(), "New");
    }

    #[test]
    fn frame_rect_roundtrip() {
        let mut frame = Frame::new(Box::new(Button::new("OK")), "Test");
        frame.set_rect(10, 20, 300, 400);
        assert_eq!(frame.rect(), (10, 20, 300, 400));
    }
}

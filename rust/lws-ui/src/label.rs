//! Label control — non-interactive text display.

use crate::canvas::{Canvas, FontRole};
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Label — a read-only text control.
pub struct Label {
    pub base: BaseControl,
    pub text: String,
    pub wrap: bool,
    pub font_role: FontRole,
}

impl Label {
    pub fn new(text: &str) -> Self {
        Self {
            base: BaseControl::new(text.len() as i32 * 8 + 4, 20),
            text: text.to_string(),
            wrap: false,
            font_role: FontRole::Body,
        }
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.base.width = text.len() as i32 * 8 + 4;
    }

    pub fn set_wrap(&mut self, wrap: bool) {
        self.wrap = wrap;
    }

    pub fn set_font_role(&mut self, role: FontRole) {
        self.font_role = role;
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

impl Control for Label {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(20, 16)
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
        let _ = canvas.fill_rect(rect, Color::new(255, 255, 255, 255));
        let _ = canvas.draw_text(
            &self.text,
            Point::new(self.base.x + 4, self.base.y + 2),
            Color::new(0, 0, 0, 255),
            12.0,
        );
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

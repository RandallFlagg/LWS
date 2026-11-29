//! RadioButton control — mutually exclusive selection within a group.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};

/// RadioButton — a mutually exclusive selection within a group.
pub struct RadioButton {
    pub base: BaseControl,
    pub text: String,
    pub group: String,
    pub selected: bool,
    pub on_select: Option<Box<dyn FnMut(bool)>>,
}

impl RadioButton {
    pub fn new(text: &str, group: &str) -> Self {
        Self {
            base: BaseControl::new(20, 20),
            text: text.to_string(),
            group: group.to_string(),
            selected: false,
            on_select: None,
        }
    }

    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
    }

    pub fn is_selected(&self) -> bool {
        self.selected
    }

    pub fn on_select<F>(&mut self, f: F)
    where
        F: FnMut(bool) + 'static,
    {
        self.on_select = Some(Box::new(f));
    }
}

impl Control for RadioButton {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.text.len() as i32 * 8 + 24, 20)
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

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::MouseButtonEvent;
        match event {
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: true,
                position: Point { x, y },
                ..
            }) => {
                if self.base.enabled
                    && !self.selected
                    && *x >= self.base.x
                    && *x < self.base.x + self.base.width
                    && *y >= self.base.y
                    && *y < self.base.y + self.base.height
                {
                    self.selected = true;
                    if let Some(ref mut f) = self.on_select {
                        f(true);
                    }
                    EventResponse::Handled
                } else {
                    EventResponse::Unhandled
                }
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let size = self.base.height.min(20);
        let center_x = self.base.x + size / 2;
        let center_y = self.base.y + size / 2;
        let radius = size / 2 - 2;
        let border_color = lws_core::bitmap::Color::new(128, 128, 128, 255);
        let text_color = lws_core::bitmap::Color::new(0, 0, 0, 255);
        let _ = canvas.stroke_circle(
            lws_core::window_types::Point::new(center_x, center_y),
            radius as f64,
            1.0,
            border_color,
        );
        if self.selected {
            let _ = canvas.fill_circle(
                lws_core::window_types::Point::new(center_x, center_y),
                (radius - 2).max(2) as f64,
                lws_core::bitmap::Color::new(0, 120, 215, 255),
            );
        }
        let text_x = self.base.x + size + 4;
        let text_y = self.base.y + 2;
        let _ = canvas.draw_text(
            &self.text,
            lws_core::window_types::Point::new(text_x, text_y),
            text_color,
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

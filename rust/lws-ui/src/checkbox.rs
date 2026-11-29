//! CheckBox control — toggleable boolean control.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use crate::menu::MenuItem;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};

/// CheckBox — a toggleable boolean control.
pub struct CheckBox {
    pub base: BaseControl,
    pub text: String,
    pub checked: bool,
    pub on_toggle: Option<Box<dyn FnMut(bool)>>,
    pub context_menu_provider: Option<Box<dyn FnMut() -> Vec<MenuItem>>>,
}

impl CheckBox {
    pub fn new(text: &str) -> Self {
        Self {
            base: BaseControl::new(20, 20),
            text: text.to_string(),
            checked: false,
            on_toggle: None,
            context_menu_provider: None,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    pub fn is_checked(&self) -> bool {
        self.checked
    }

    pub fn on_toggle<F>(&mut self, f: F)
    where
        F: FnMut(bool) + 'static,
    {
        self.on_toggle = Some(Box::new(f));
    }

    /// Sets a context menu provider callback. The callback returns menu items
    /// to show when the user right-clicks the checkbox.
    pub fn set_context_menu_provider<F>(&mut self, f: F)
    where
        F: FnMut() -> Vec<MenuItem> + 'static,
    {
        self.context_menu_provider = Some(Box::new(f));
    }
}

impl Control for CheckBox {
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
                    && *x >= self.base.x
                    && *x < self.base.x + self.base.width
                    && *y >= self.base.y
                    && *y < self.base.y + self.base.height
                {
                    self.checked = !self.checked;
                    if let Some(ref mut f) = self.on_toggle {
                        f(self.checked);
                    }
                    EventResponse::Handled
                } else {
                    EventResponse::Unhandled
                }
            }
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Right,
                pressed: true,
                ..
            }) => {
                if self.base.enabled && self.context_menu_provider.is_some() {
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
        let check_size = self.base.height.min(20);
        let check_rect = lws_core::window_types::Rect::new(
            lws_core::window_types::Point::new(self.base.x, self.base.y),
            lws_core::window_types::LogicalSize::new(check_size, check_size),
        );
        let bg = if self.checked {
            lws_core::bitmap::Color::new(0, 120, 215, 255)
        } else {
            lws_core::bitmap::Color::new(255, 255, 255, 255)
        };
        let border = lws_core::bitmap::Color::new(128, 128, 128, 255);
        let text_color = lws_core::bitmap::Color::new(0, 0, 0, 255);
        let _ = canvas.fill_rect(check_rect, bg);
        let _ = canvas.draw_rect(check_rect, border, 1.0);
        if self.checked {
            // Draw a simple check mark
            let cx = self.base.x + check_size / 2;
            let cy = self.base.y + check_size / 2;
            let _ = canvas.draw_rect(
                lws_core::window_types::Rect::new(
                    lws_core::window_types::Point::new(cx - 2, cy - 2),
                    lws_core::window_types::LogicalSize::new(4, 4),
                ),
                lws_core::bitmap::Color::new(255, 255, 255, 255),
                0.0,
            );
        }
        let text_x = self.base.x + check_size + 4;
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

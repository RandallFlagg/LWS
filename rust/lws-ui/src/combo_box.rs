//! ComboBox control — drop-down list of choices backed by RadioButtons.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};

/// A single choice in a ComboBox.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub label: String,
    pub value: String,
}

impl Choice {
    pub fn new(label: &str, value: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
        }
    }
}

/// ComboBox — a drop-down list of choices.
pub struct ComboBox {
    pub base: BaseControl,
    pub choices: Vec<Choice>,
    pub value: String,
    pub expanded: bool,
    pub on_change: Option<Box<dyn FnMut(&str)>>,
}

impl ComboBox {
    pub fn new(choices: Vec<Choice>) -> Self {
        let default_value = choices.first().map(|c| c.label.clone()).unwrap_or_default();
        Self {
            base: BaseControl::new(120, 24),
            choices,
            value: default_value,
            expanded: false,
            on_change: None,
        }
    }

    pub fn set_value(&mut self, value: &str) {
        self.value = value.to_string();
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn on_change<F>(&mut self, f: F)
    where
        F: FnMut(&str) + 'static,
    {
        self.on_change = Some(Box::new(f));
    }

    fn select(&mut self, label: &str) {
        if self.value != label {
            self.value = label.to_string();
            self.expanded = false;
            if let Some(ref mut f) = self.on_change {
                f(&self.value);
            }
        } else {
            self.expanded = false;
        }
    }
}

impl Control for ComboBox {
    fn desired_size(&self) -> LogicalSize {
        let max_width = self
            .choices
            .iter()
            .map(|c| c.label.len() as i32 * 8 + 24)
            .max()
            .unwrap_or(120);
        LogicalSize::new(max_width.max(self.base.width), self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(60, 20)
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
                    if !self.expanded {
                        self.expanded = true;
                    } else {
                        // Click on expanded list — select a choice based on y position
                        let item_height = 20;
                        let index = (*y - self.base.y - self.base.height) / item_height;
                        if let Some(choice) = self.choices.get(index as usize) {
                            let label = choice.label.clone();
                            self.select(&label);
                        }
                    }
                    EventResponse::Handled
                } else if self.expanded {
                    // Click outside collapses
                    self.expanded = false;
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
        let field_rect = lws_core::window_types::Rect::new(
            lws_core::window_types::Point::new(self.base.x, self.base.y),
            lws_core::window_types::LogicalSize::new(self.base.width, self.base.height),
        );
        let bg = lws_core::bitmap::Color::new(255, 255, 255, 255);
        let border = lws_core::bitmap::Color::new(128, 128, 128, 255);
        let text_color = lws_core::bitmap::Color::new(0, 0, 0, 255);
        let muted = lws_core::bitmap::Color::new(128, 128, 128, 255);
        let _ = canvas.fill_rect(field_rect, bg);
        let _ = canvas.draw_rect(field_rect, border, 1.0);
        // Draw value text
        let _ = canvas.draw_text(
            &self.value,
            lws_core::window_types::Point::new(self.base.x + 4, self.base.y + 2),
            text_color,
            12.0,
        );
        // Draw drop-down arrow on the right
        let arrow_x = self.base.x + self.base.width - 16;
        let arrow_y = self.base.y + self.base.height / 2 - 2;
        let _ = canvas.fill_rect(
            lws_core::window_types::Rect::new(
                lws_core::window_types::Point::new(arrow_x, arrow_y),
                lws_core::window_types::LogicalSize::new(8, 4),
            ),
            muted,
        );
        if self.expanded {
            // Draw expanded list items
            let item_h = 20;
            for (i, choice) in self.choices.iter().enumerate() {
                let item_rect = lws_core::window_types::Rect::new(
                    lws_core::window_types::Point::new(
                        self.base.x,
                        self.base.y + self.base.height + i as i32 * item_h,
                    ),
                    lws_core::window_types::LogicalSize::new(self.base.width, item_h),
                );
                let item_bg = if self.value == choice.label {
                    lws_core::bitmap::Color::new(0, 120, 215, 255)
                } else {
                    lws_core::bitmap::Color::new(255, 255, 255, 255)
                };
                let _ = canvas.fill_rect(item_rect, item_bg);
                let _ = canvas.draw_text(
                    &choice.label,
                    lws_core::window_types::Point::new(
                        self.base.x + 4,
                        self.base.y + self.base.height + i as i32 * item_h + 2,
                    ),
                    lws_core::bitmap::Color::new(0, 0, 0, 255),
                    12.0,
                );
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

impl Default for ComboBox {
    fn default() -> Self {
        Self::new(vec![])
    }
}

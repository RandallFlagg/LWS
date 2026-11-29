//! RadioGroup control — mutually exclusive group of radio buttons.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};
use std::cell::Cell;
use std::rc::Rc;

/// Orientation of a RadioGroup's items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
}

/// A choice in a RadioGroup or ComboBox: a display label and an underlying value.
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

/// A radio button item within a RadioGroup.
struct RadioItem {
    id: u64,
    choice: Choice,
    selected: Cell<bool>,
}

/// RadioGroup — a mutually exclusive group of radio buttons.
pub struct RadioGroup {
    pub base: BaseControl,
    pub items: Vec<RadioItem>,
    pub selected_value: Option<String>,
    pub orientation: Orientation,
    pub on_change: Option<Box<dyn FnMut(&str)>>,
    item_height: i32,
}

impl RadioGroup {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(120, 60),
            items: Vec::new(),
            selected_value: None,
            orientation: Orientation::Vertical,
            on_change: None,
            item_height: 20,
        }
    }

    pub fn new_with_choices(choices: Vec<Choice>) -> Self {
        let mut group = Self::new();
        for (i, choice) in choices.into_iter().enumerate() {
            group.items.push(RadioItem {
                id: i as u64,
                choice,
                selected: Cell::new(false),
            });
        }
        if let Some(first) = group.items.first() {
            group.selected_value = Some(first.choice.value.clone());
            first.selected.set(true);
        }
        group
    }

    pub fn add_item(&mut self, choice: Choice) {
        let id = self.items.len() as u64;
        self.items.push(RadioItem {
            id,
            choice,
            selected: Cell::new(false),
        });
        self.base.height = self.item_height * (self.items.len() as i32 + 1);
    }

    pub fn set_orientation(&mut self, orientation: Orientation) {
        self.orientation = orientation;
    }

    pub fn value(&self) -> Option<&str> {
        self.selected_value.as_deref()
    }

    pub fn set_value(&mut self, value: &str) {
        if self.selected_value.as_deref() == Some(value) {
            return;
        }
        for item in &self.items {
            item.selected.set(item.choice.value == value);
        }
        if self.items.iter().any(|i| i.choice.value == value) {
            self.selected_value = Some(value.to_string());
            if let Some(ref mut f) = self.on_change {
                f(value);
            }
        }
    }

    pub fn selected_value(&self) -> Option<&str> {
        self.selected_value.as_deref()
    }

    pub fn on_change<F>(&mut self, f: F)
    where
        F: FnMut(&str) + 'static,
    {
        self.on_change = Some(Box::new(f));
    }

    fn select_value(&mut self, value: &str) {
        if self.selected_value.as_deref() == Some(value) {
            return;
        }
        for item in &self.items {
            item.selected.set(item.choice.value == value);
        }
        self.selected_value = Some(value.to_string());
        if let Some(ref mut f) = self.on_change {
            f(value);
        }
    }
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for RadioGroup {
    fn desired_size(&self) -> LogicalSize {
        match self.orientation {
            Orientation::Vertical => {
                let max_w = self
                    .items
                    .iter()
                    .map(|i| i.choice.label.len() as i32 * 8 + 24)
                    .max()
                    .unwrap_or(60);
                LogicalSize::new(max_w, self.item_height * (self.items.len() as i32 + 1))
            }
            Orientation::Horizontal => {
                let total_w: i32 = self
                    .items
                    .iter()
                    .map(|i| i.choice.label.len() as i32 * 8 + 24)
                    .sum();
                LogicalSize::new(total_w.max(60), self.item_height + 10)
            }
        }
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
                if !self.base.enabled {
                    return EventResponse::Unhandled;
                }
                // Find the clicked item first (avoid borrow conflict)
                let clicked_value: Option<String> = self.items.iter().find_map(|item| {
                    let row_y = match self.orientation {
                        Orientation::Vertical => {
                            self.base.y + self.item_height * (item.id as i32 + 1)
                        }
                        Orientation::Horizontal => self.base.y,
                    };
                    let row_x = match self.orientation {
                        Orientation::Vertical => self.base.x,
                        Orientation::Horizontal => {
                            self.base.x + self.item_height * (item.id as i32 + 1)
                        }
                    };
                    let row_w = match self.orientation {
                        Orientation::Vertical => self.base.width,
                        Orientation::Horizontal => self.item_height,
                    };
                    let row_h = self.item_height;
                    if *x >= row_x && *x < row_x + row_w && *y >= row_y && *y < row_y + row_h {
                        Some(item.choice.value.clone())
                    } else {
                        None
                    }
                });
                if let Some(value) = clicked_value {
                    self.select_value(&value);
                    return EventResponse::Handled;
                }
                EventResponse::Unhandled
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let item_h = self.item_height;
        for item in &self.items {
            let row_y = match self.orientation {
                Orientation::Vertical => self.base.y + item_h * (item.id as i32 + 1),
                Orientation::Horizontal => self.base.y,
            };
            let row_x = match self.orientation {
                Orientation::Vertical => self.base.x,
                Orientation::Horizontal => self.base.x + item_h * (item.id as i32 + 1),
            };
            let selected = self.selected_value.as_deref() == Some(&item.choice.value);
            let size = item_h.min(20);
            let center_x = row_x + size / 2;
            let center_y = row_y + size / 2;
            let radius = size / 2 - 2;
            let border_color = lws_core::bitmap::Color::new(128, 128, 128, 255);
            let text_color = lws_core::bitmap::Color::new(0, 0, 0, 255);
            let _ = canvas.stroke_circle(
                lws_core::window_types::Point::new(center_x, center_y),
                radius as f64,
                1.0,
                border_color,
            );
            if selected {
                let _ = canvas.fill_circle(
                    lws_core::window_types::Point::new(center_x, center_y),
                    (radius - 2).max(2) as f64,
                    lws_core::bitmap::Color::new(0, 120, 215, 255),
                );
            }
            let text_x = row_x + size + 4;
            let text_y = row_y + 2;
            let _ = canvas.draw_text(
                &item.choice.label,
                lws_core::window_types::Point::new(text_x, text_y),
                text_color,
                12.0,
            );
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
    use lws_core::event::MouseButtonEvent;

    #[test]
    fn radiogroup_default_properties() {
        let group = RadioGroup::new();
        assert_eq!(group.value(), None);
        assert!(group.base.enabled);
        assert_eq!(group.orientation, Orientation::Vertical);
    }

    #[test]
    fn radiogroup_new_with_choices() {
        let group = RadioGroup::new_with_choices(vec![
            Choice::new("Fast", "fast"),
            Choice::new("Balanced", "balanced"),
        ]);
        assert_eq!(group.value(), Some("fast"));
    }

    #[test]
    fn radiogroup_add_item_and_select() {
        let mut group = RadioGroup::new();
        group.add_item(Choice::new("Option A", "a"));
        group.add_item(Choice::new("Option B", "b"));
        group.set_rect(0, 0, 100, 60);

        assert_eq!(group.value(), None);
        group.set_value("b");
        assert_eq!(group.value(), Some("b"));
    }

    #[test]
    fn radiogroup_on_change_callback() {
        let mut group = RadioGroup::new();
        group.add_item(Choice::new("Option A", "a"));
        group.add_item(Choice::new("Option B", "b"));
        group.set_rect(0, 0, 100, 60);

        let selected = Rc::new(Cell::new(None));
        let selected_c = Rc::clone(&selected);
        group.on_change(move |v| {
            selected_c.set(Some(v.to_string()));
        });

        group.set_value("a");
        assert_eq!(selected.take(), Some("a".to_string()));
    }

    #[test]
    fn radiogroup_mutually_exclusive() {
        let mut group = RadioGroup::new();
        group.add_item(Choice::new("Option A", "a"));
        group.add_item(Choice::new("Option B", "b"));

        group.set_value("a");
        assert_eq!(group.value(), Some("a"));

        group.set_value("b");
        assert_eq!(group.value(), Some("b"));

        // Only one selected at a time
        assert_ne!(group.value(), Some("a"));
    }

    #[test]
    fn radiogroup_disabled_ignores_click() {
        let mut group = RadioGroup::new();
        group.add_item(Choice::new("Option A", "a"));
        group.set_rect(0, 0, 100, 20);
        group.set_enabled(false);

        // Click within bounds but disabled — should not select
        let clicked = Rc::new(Cell::new(false));
        let clicked_c = Rc::clone(&clicked);
        group.on_change(move |_| {
            clicked_c.set(true);
        });

        // Simulate a click — but handle_event checks enabled first
        group.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
            button: MouseButton::Left,
            pressed: true,
            position: Point::new(5, 5),
            click_count: 1,
        }));

        assert_eq!(group.value(), None);
        assert!(!clicked.get());
    }

    #[test]
    fn radiogroup_rect_roundtrip() {
        let mut group = RadioGroup::new();
        group.set_rect(5, 6, 100, 60);
        assert_eq!(group.rect(), (5, 6, 100, 60));
    }

    #[test]
    fn radiogroup_orientation_horizontal() {
        let mut group = RadioGroup::new();
        group.add_item(Choice::new("A", "a"));
        group.add_item(Choice::new("B", "b"));
        group.set_orientation(Orientation::Horizontal);
        assert_eq!(group.orientation, Orientation::Horizontal);
    }
}

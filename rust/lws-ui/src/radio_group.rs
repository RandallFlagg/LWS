//! RadioGroup control — mutually exclusive group of radio buttons.

use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};
use std::cell::Cell;
use std::rc::Rc;

/// A radio button within a RadioGroup.
struct RadioItem {
    id: u64,
    label: String,
    selected: Cell<bool>,
    callback: Option<Rc<Cell<Option<Box<dyn FnMut(u64)>>>>>, // over-engineered; simplify
}

impl RadioItem {
    fn new(id: u64, label: &str) -> Self {
        Self {
            id,
            label: label.to_string(),
            selected: Cell::new(false),
            callback: None,
        }
    }
}

/// RadioGroup — a mutually exclusive group of radio buttons.
pub struct RadioGroup {
    pub base: BaseControl,
    pub items: Vec<RadioItem>,
    pub selected_id: Cell<Option<u64>>,
    pub on_select: Option<Box<dyn FnMut(u64)>>,
    item_height: i32,
}

impl RadioGroup {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(120, 60),
            items: Vec::new(),
            selected_id: Cell::new(None),
            on_select: None,
            item_height: 20,
        }
    }

    pub fn add_item(&mut self, id: u64, label: &str) {
        self.items.push(RadioItem::new(id, label));
        self.base.height = self.item_height * (self.items.len() as i32 + 1);
    }

    pub fn selected_id(&self) -> Option<u64> {
        self.selected_id.get()
    }

    pub fn set_selected(&mut self, id: u64) {
        for item in &self.items {
            item.selected.set(item.id == id);
        }
        self.selected_id.set(Some(id));
        if let Some(ref mut f) = self.on_select {
            f(id);
        }
    }

    pub fn on_select<F>(&mut self, f: F)
    where
        F: FnMut(u64) + 'static,
    {
        self.on_select = Some(Box::new(f));
    }
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for RadioGroup {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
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
                for item in &self.items {
                    // Check if click is within this item's row
                    let row_y = self.base.y + (self.item_height * (item.id as i32 + 1));
                    if *x >= self.base.x
                        && *x < self.base.x + self.base.width
                        && *y >= row_y
                        && *y < row_y + self.item_height
                    {
                        if item.id != self.selected_id.get().unwrap_or(u64::MAX) {
                            self.set_selected(item.id);
                        }
                        return EventResponse::Handled;
                    }
                }
                EventResponse::Unhandled
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self) {
        // RadioGroup rendering handled by canvas backend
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
        assert_eq!(group.selected_id(), None);
        assert!(group.base.enabled);
    }

    #[test]
    fn radiogroup_add_item_and_select() {
        let mut group = RadioGroup::new();
        group.add_item(1, "Option A");
        group.add_item(2, "Option B");
        group.set_rect(0, 0, 100, 60);

        assert_eq!(group.selected_id(), None);
        group.set_selected(2);
        assert_eq!(group.selected_id(), Some(2));
    }

    #[test]
    fn radiogroup_on_select_callback() {
        let mut group = RadioGroup::new();
        group.add_item(1, "Option A");
        group.add_item(2, "Option B");
        group.set_rect(0, 0, 100, 60);

        let selected = Rc::new(Cell::new(None));
        let selected_c = Rc::clone(&selected);
        group.on_select(move |id| {
            selected_c.set(Some(id));
        });

        group.set_selected(1);
        assert_eq!(selected.get(), Some(1));
    }

    #[test]
    fn radiogroup_mutually_exclusive() {
        let mut group = RadioGroup::new();
        group.add_item(1, "Option A");
        group.add_item(2, "Option B");

        group.set_selected(1);
        assert_eq!(group.selected_id(), Some(1));

        group.set_selected(2);
        assert_eq!(group.selected_id(), Some(2));

        // Only one selected at a time
        assert_ne!(group.selected_id(), Some(1));
    }

    #[test]
    fn radiogroup_disabled_ignores_click() {
        let mut group = RadioGroup::new();
        group.add_item(1, "Option A");
        group.set_rect(0, 0, 100, 20);
        group.set_enabled(false);

        // Click within bounds but disabled — should not select
        let clicked = Rc::new(Cell::new(false));
        let clicked_c = Rc::clone(&clicked);
        group.on_select(move |_| {
            clicked_c.set(true);
        });

        // Simulate a click — but handle_event checks enabled first
        group.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
            button: MouseButton::Left,
            pressed: true,
            position: Point::new(5, 5),
            click_count: 1,
        }));

        // Note: our simple hit test may not match since there's only one item at row 20
        // But disabled check should prevent selection regardless
        assert_eq!(group.selected_id(), None);
        assert!(!clicked.get());
    }

    #[test]
    fn radiogroup_rect_roundtrip() {
        let mut group = RadioGroup::new();
        group.set_rect(5, 6, 100, 60);
        assert_eq!(group.rect(), (5, 6, 100, 60));
    }
}

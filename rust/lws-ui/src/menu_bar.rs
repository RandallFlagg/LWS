//! MenuBar — a horizontal menu bar with clickable items, submenus, and checkmarks.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// A single menu item.
pub struct MenuItem {
    pub label: String,
    pub enabled: bool,
    pub checked: bool,
    pub separator: bool,
    pub submenu: Option<Vec<MenuItem>>,
    pub on_click: Option<Box<dyn FnMut()>>,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            enabled: true,
            checked: false,
            separator: false,
            submenu: None,
            on_click: None,
        }
    }

    pub fn separator() -> Self {
        Self {
            label: String::new(),
            enabled: false,
            checked: false,
            separator: true,
            submenu: None,
            on_click: None,
        }
    }

    pub fn on_click<F>(&mut self, f: F)
    where
        F: FnMut() + 'static,
    {
        self.on_click = Some(Box::new(f));
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    pub fn add_submenu(&mut self, items: Vec<MenuItem>) {
        self.submenu = Some(items);
    }
}

/// MenuBar — a horizontal bar of menu items with submenu and checkmark support.
pub struct MenuBar {
    pub base: BaseControl,
    pub items: Vec<MenuItem>,
    pub hovered: Option<usize>,
    pub item_width: i32,
    pub open_submenu: Option<usize>,
}

impl MenuBar {
    /// Creates a MenuBar with the given items.
    pub fn with_items(items: Vec<MenuItem>) -> Self {
        Self {
            base: BaseControl::new(items.len() as i32 * 100 + 40, 24),
            items,
            hovered: None,
            item_width: 100,
            open_submenu: None,
        }
    }

    pub fn new() -> Self {
        Self {
            base: BaseControl::new(400, 24),
            items: Vec::new(),
            hovered: None,
            item_width: 100,
            open_submenu: None,
        }
    }

    pub fn add_item(&mut self, item: MenuItem) {
        self.items.push(item);
    }

    /// Replaces all menu items with the given items.
    pub fn set_items(&mut self, items: Vec<MenuItem>) {
        self.items = items;
    }

    pub fn add_menu(&mut self, title: &str) -> &mut Vec<MenuItem> {
        self.items.push(MenuItem {
            label: title.to_string(),
            enabled: true,
            checked: false,
            separator: false,
            submenu: Some(Vec::new()),
            on_click: None,
        });
        match &mut self.items.last_mut().unwrap().submenu {
            Some(items) => items,
            None => unreachable!(),
        }
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    pub fn set_item_width(&mut self, width: i32) {
        self.item_width = width;
    }

    pub fn set_checked(&mut self, index: usize, checked: bool) {
        if let Some(item) = self.items.get_mut(index) {
            item.checked = checked;
        }
    }
}

impl Default for MenuBar {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for MenuBar {
    fn desired_size(&self) -> LogicalSize {
        let total_w: i32 = self.items.iter().map(|_| self.item_width).sum();
        LogicalSize::new(total_w.max(self.base.width), self.base.height)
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
                if self.base.enabled && self.base.visible {
                    let relative_x = *x - self.base.x;
                    let idx = (relative_x / self.item_width.max(1)) as usize;
                    if idx < self.items.len() && self.items[idx].enabled {
                        if let Some(ref mut f) = self.items[idx].on_click {
                            f();
                        }
                        // If item has a submenu, toggle it
                        if self.items[idx].submenu.is_some() {
                            self.open_submenu = if self.open_submenu == Some(idx) {
                                None
                            } else {
                                Some(idx)
                            };
                            self.hovered = Some(idx);
                        }
                        return EventResponse::Handled;
                    }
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
        let rect = Rect::new(
            Point::new(self.base.x, self.base.y),
            LogicalSize::new(self.base.width, self.base.height),
        );
        let _ = canvas.fill_rect(rect, Color::new(240, 240, 240, 255));
        let _ = canvas.draw_rect(rect, Color::new(160, 160, 160, 255), 1.0);
        let mut cx = self.base.x;
        for (i, item) in self.items.iter().enumerate() {
            let item_rect = Rect::new(
                Point::new(cx, self.base.y),
                LogicalSize::new(self.item_width, self.base.height),
            );
            let is_hovered = self.hovered.map_or(false, |h| h == i);
            let is_open = self.open_submenu.map_or(false, |h| h == i);

            if is_hovered || is_open {
                let _ = canvas.fill_rect(item_rect, Color::new(200, 200, 200, 255));
            }
            if item.separator {
                let _ = canvas.draw_rect(item_rect, Color::new(160, 160, 160, 255), 1.0);
            } else {
                let _ = canvas.draw_rect(item_rect, Color::new(160, 160, 160, 255), 1.0);
                let text_color = if item.enabled {
                    Color::new(0, 0, 0, 255)
                } else {
                    Color::new(160, 160, 160, 255)
                };
                let mut display_label = item.label.clone();
                if item.checked {
                    display_label = format!("[{}]", item.label);
                }
                if item.submenu.is_some() {
                    display_label.push_str(" ▸");
                }
                let _ = canvas.draw_text(
                    &display_label,
                    Point::new(cx + 8, self.base.y + 6),
                    text_color,
                    11.0,
                );
            }
            cx += self.item_width;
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
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn menu_bar_add_item() {
        let mut bar = MenuBar::new();
        bar.add_item(MenuItem::new("File"));
        assert_eq!(bar.item_count(), 1);
    }

    #[test]
    fn menu_bar_add_menu_with_submenu() {
        let mut bar = MenuBar::new();
        let items = bar.add_menu("Scene");
        items.push(MenuItem::new("Circles"));
        items.push(MenuItem::new("Tiles"));
        assert_eq!(bar.item_count(), 1);
    }

    #[test]
    fn menu_bar_item_on_click() {
        let mut item = MenuItem::new("Test");
        let clicked = Rc::new(Cell::new(false));
        let clicked2 = Rc::clone(&clicked);
        item.on_click(move || clicked2.set(true));
        if let Some(ref mut f) = item.on_click {
            f();
        }
        assert!(clicked.get());
    }

    #[test]
    fn menu_bar_checked_item() {
        let mut item = MenuItem::new("Dark");
        item.set_checked(true);
        assert!(item.checked);
    }

    #[test]
    fn menu_bar_separator() {
        let sep = MenuItem::separator();
        assert!(sep.separator);
        assert!(!sep.enabled);
    }

    #[test]
    fn menu_bar_with_items() {
        let bar = MenuBar::with_items(vec![MenuItem::new("File"), MenuItem::new("Edit")]);
        assert_eq!(bar.item_count(), 2);
    }

    #[test]
    fn menu_bar_set_items() {
        let mut bar = MenuBar::new();
        bar.add_item(MenuItem::new("File"));
        assert_eq!(bar.item_count(), 1);
        bar.set_items(vec![MenuItem::new("View"), MenuItem::new("Help")]);
        assert_eq!(bar.item_count(), 2);
    }
}

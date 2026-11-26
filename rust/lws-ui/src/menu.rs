//! Context menus and menu bars.

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::Point;

/// A menu item.
pub struct MenuItem {
    pub id: u64,
    pub text: String,
    pub enabled: bool,
    pub checked: bool,
    pub separator: bool,
    pub submenu: Option<Vec<MenuItem>>,
    pub on_click: Option<Box<dyn FnMut(u64)>>,
}

impl MenuItem {
    pub fn new(id: u64, text: &str) -> Self {
        Self {
            id,
            text: text.to_string(),
            enabled: true,
            checked: false,
            separator: false,
            submenu: None,
            on_click: None,
        }
    }

    pub fn separator() -> Self {
        Self {
            id: 0,
            text: String::new(),
            enabled: false,
            checked: false,
            separator: true,
            submenu: None,
            on_click: None,
        }
    }

    pub fn on_click<F>(&mut self, f: F)
    where
        F: FnMut(u64) + 'static,
    {
        self.on_click = Some(Box::new(f));
    }
}

/// A context menu shown at a position.
pub struct ContextMenu {
    pub items: Vec<MenuItem>,
    pub position: Point,
    pub visible: bool,
}

impl ContextMenu {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            position: Point::new(0, 0),
            visible: false,
        }
    }

    pub fn add_item(&mut self, item: MenuItem) {
        self.items.push(item);
    }

    pub fn show(&mut self, x: i32, y: i32) {
        self.position = Point::new(x, y);
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn click_item(&mut self, id: u64) -> EventResponse {
        for item in &mut self.items {
            if item.id == id && item.enabled {
                if let Some(ref mut f) = item.on_click {
                    f(id);
                }
                self.hide();
                return EventResponse::Handled;
            }
            if let Some(ref mut submenu) = item.submenu {
                for subitem in submenu.iter_mut() {
                    if subitem.id == id && subitem.enabled {
                        if let Some(ref mut f) = subitem.on_click {
                            f(id);
                        }
                        self.hide();
                        return EventResponse::Handled;
                    }
                }
            }
        }
        EventResponse::Unhandled
    }
}

impl Default for ContextMenu {
    fn default() -> Self {
        Self::new()
    }
}

/// A menu bar with top-level menus.
pub struct MenuBar {
    pub menus: Vec<(String, Vec<MenuItem>)>,
    pub visible: bool,
}

impl MenuBar {
    pub fn new() -> Self {
        Self {
            menus: Vec::new(),
            visible: false,
        }
    }

    pub fn add_menu(&mut self, title: &str) -> &mut Vec<MenuItem> {
        self.menus.push((title.to_string(), Vec::new()));
        &mut self.menus.last_mut().unwrap().1
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }
}

impl Default for MenuBar {
    fn default() -> Self {
        Self::new()
    }
}

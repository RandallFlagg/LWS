//! FilePicker — a path input with a browse button.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control, EditPhase};
use crate::textbox::TextBox;
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// FilePicker — shows a path and a browse button; emits the selected path.
pub struct FilePicker {
    pub base: BaseControl,
    pub path: TextBox,
    pub on_path_changed: Option<Box<dyn FnMut(String)>>,
    pub on_edit: Option<Box<dyn FnMut(String, EditPhase)>>,
}

impl FilePicker {
    pub fn new(path: &str) -> Self {
        Self {
            base: BaseControl::new(240, 24),
            path: TextBox::with_text(path),
            on_path_changed: None,
            on_edit: None,
        }
    }

    pub fn on_edit<F>(&mut self, f: F)
    where
        F: FnMut(String, EditPhase) + 'static,
    {
        self.on_edit = Some(Box::new(f));
    }

    pub fn set_path(&mut self, path: &str) {
        self.path.set_text(path);
        if let Some(ref mut f) = self.on_path_changed {
            f(path.to_string());
        }
    }

    pub fn on_path_changed<F>(&mut self, f: F)
    where
        F: FnMut(String) + 'static,
    {
        self.on_path_changed = Some(Box::new(f));
    }
}

impl Control for FilePicker {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(120, 20)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        let button_w = 70;
        self.path
            .set_rect(x, y, width.saturating_sub(button_w + 8), height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        if self.path.handle_event(event) == EventResponse::Handled {
            let p = self.path.draft().to_string();
            if let Some(ref mut f) = self.on_path_changed {
                f(p.clone());
            }
            if let Some(ref mut f) = self.on_edit {
                f(p, EditPhase::Preview);
            }
            return EventResponse::Handled;
        }
        EventResponse::Unhandled
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        self.path.paint(canvas);
        let button_x = self.base.x + self.base.width.saturating_sub(70);
        let button_rect = Rect::new(
            Point::new(button_x, self.base.y),
            LogicalSize::new(70, self.base.height),
        );
        let _ = canvas.fill_rect(button_rect, Color::new(230, 230, 230, 255));
        let _ = canvas.draw_rect(button_rect, Color::new(160, 160, 160, 255), 1.0);
        let _ = canvas.draw_text(
            "Browse",
            Point::new(button_x + 18, self.base.y + 6),
            Color::new(0, 0, 0, 255),
            11.0,
        );
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
        self.path.set_enabled(enabled);
    }

    fn is_visible(&self) -> bool {
        self.base.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
        self.path.set_visible(visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn file_picker_default_path() {
        let picker = FilePicker::new("/home/user/file.txt");
        assert_eq!(picker.path.text(), "/home/user/file.txt");
    }

    #[test]
    fn file_picker_set_path_triggers_callback() {
        let mut picker = FilePicker::new("/a.txt");
        let changed = Rc::new(RefCell::new(None));
        let changed2 = Rc::clone(&changed);
        picker.on_path_changed(move |p| *changed2.borrow_mut() = Some(p));
        picker.set_path("/b.txt");
        assert_eq!(*changed.borrow(), Some("/b.txt".to_string()));
    }
}

//! ColorPicker — a color swatch with a text input for hex color values.

use crate::canvas::Canvas;
use crate::color_swatch::ColorSwatch;
use crate::control::{BaseControl, Control, EditPhase};
use crate::textbox::TextBox;
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// ColorPicker — combines a ColorSwatch with a text field for hex color input.
pub struct ColorPicker {
    pub base: BaseControl,
    pub swatch: ColorSwatch,
    pub text: TextBox,
    pub on_color_changed: Option<Box<dyn FnMut(Color)>>,
    pub on_edit: Option<Box<dyn FnMut(Color, EditPhase)>>,
}

impl ColorPicker {
    pub fn new(color: Color) -> Self {
        let hex = format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b);
        Self {
            base: BaseControl::new(140, 44),
            swatch: ColorSwatch::new(color),
            text: TextBox::with_text(&hex),
            on_color_changed: None,
            on_edit: None,
        }
    }

    pub fn on_edit<F>(&mut self, f: F)
    where
        F: FnMut(Color, EditPhase) + 'static,
    {
        self.on_edit = Some(Box::new(f));
    }

    pub fn set_color(&mut self, color: Color) {
        self.swatch.set_color(color);
        let hex = format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b);
        self.text.set_text(&hex);
        if let Some(ref mut f) = self.on_color_changed {
            f(color);
        }
    }

    pub fn color(&self) -> Color {
        self.swatch.color
    }

    pub fn on_color_changed<F>(&mut self, f: F)
    where
        F: FnMut(Color) + 'static,
    {
        self.on_color_changed = Some(Box::new(f));
    }

    fn parse_hex(&self) -> Option<Color> {
        let s = self.text.draft().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(Color::new(r, g, b, 255))
    }
}

impl Control for ColorPicker {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(100, 30)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        let swatch_size = height.min(40);
        self.swatch.set_rect(x, y, swatch_size, swatch_size);
        self.text.set_rect(
            x + swatch_size + 8,
            y,
            width.saturating_sub(swatch_size + 8),
            height,
        );
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        if self.swatch.handle_event(event) == EventResponse::Handled {
            if let Some(ref mut f) = self.on_color_changed {
                f(self.swatch.color);
            }
            if let Some(ref mut f) = self.on_edit {
                f(self.swatch.color, EditPhase::Preview);
            }
            return EventResponse::Handled;
        }
        if self.text.handle_event(event) == EventResponse::Handled {
            if let Some(color) = self.parse_hex() {
                self.swatch.set_color(color);
                if let Some(ref mut f) = self.on_color_changed {
                    f(color);
                }
                if let Some(ref mut f) = self.on_edit {
                    f(color, EditPhase::Preview);
                }
            }
            return EventResponse::Handled;
        }
        EventResponse::Unhandled
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        self.swatch.paint(canvas);
        self.text.paint(canvas);
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
        self.swatch.set_enabled(enabled);
        self.text.set_enabled(enabled);
    }

    fn is_visible(&self) -> bool {
        self.base.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
        self.swatch.set_visible(visible);
        self.text.set_visible(visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn color_picker_initial_color() {
        let picker = ColorPicker::new(Color::new(255, 128, 0, 255));
        assert_eq!(picker.color(), Color::new(255, 128, 0, 255));
    }

    #[test]
    fn color_picker_set_color_triggers_callback() {
        let mut picker = ColorPicker::new(Color::new(255, 0, 0, 255));
        let changed = Rc::new(Cell::new(None));
        let changed2 = Rc::clone(&changed);
        picker.on_color_changed(move |c| changed2.set(Some(c)));
        picker.set_color(Color::new(0, 0, 255, 255));
        assert_eq!(changed.get(), Some(Color::new(0, 0, 255, 255)));
        assert_eq!(picker.color(), Color::new(0, 0, 255, 255));
    }
}

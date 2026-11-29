//! ColorSwatch — a colored rectangle that displays and picks a color.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// ColorSwatch — displays a solid color block; clicking opens a color picker.
pub struct ColorSwatch {
    pub base: BaseControl,
    pub color: Color,
    pub on_click: Option<Box<dyn FnMut()>>,
    pub on_color_changed: Option<Box<dyn FnMut(Color)>>,
}

impl ColorSwatch {
    pub fn new(color: Color) -> Self {
        Self {
            base: BaseControl::new(40, 40),
            color,
            on_click: None,
            on_color_changed: None,
        }
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
        if let Some(ref mut f) = self.on_color_changed {
            f(color);
        }
    }

    pub fn on_click<F>(&mut self, f: F)
    where
        F: FnMut() + 'static,
    {
        self.on_click = Some(Box::new(f));
    }

    pub fn on_color_changed<F>(&mut self, f: F)
    where
        F: FnMut(Color) + 'static,
    {
        self.on_color_changed = Some(Box::new(f));
    }
}

impl Control for ColorSwatch {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(20, 20)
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
                    && self.base.visible
                    && *x >= self.base.x
                    && *x < self.base.x + self.base.width
                    && *y >= self.base.y
                    && *y < self.base.y + self.base.height
                {
                    if let Some(ref mut f) = self.on_click {
                        f();
                    }
                    if let Some(ref mut f) = self.on_color_changed {
                        f(self.color);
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
        let rect = Rect::new(
            Point::new(self.base.x, self.base.y),
            LogicalSize::new(self.base.width, self.base.height),
        );
        let _ = canvas.fill_rect(rect, self.color);
        let border = Color::new(128, 128, 128, 255);
        let _ = canvas.draw_rect(rect, border, 1.0);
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
    use lws_core::event::{AnyEvent, MouseButtonEvent};
    use lws_core::input::MouseButton;
    use lws_core::window_types::Point;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn color_swatch_default_color() {
        let swatch = ColorSwatch::new(Color::new(255, 0, 0, 255));
        assert_eq!(swatch.color.r, 255);
        assert_eq!(swatch.color.g, 0);
        assert_eq!(swatch.color.b, 0);
    }

    #[test]
    fn color_swatch_set_color_triggers_callback() {
        let mut swatch = ColorSwatch::new(Color::new(255, 0, 0, 255));
        let changed = Rc::new(Cell::new(None));
        let changed2 = Rc::clone(&changed);
        swatch.on_color_changed(move |c| changed2.set(Some(c)));
        swatch.set_color(Color::new(0, 255, 0, 255));
        assert_eq!(changed.get(), Some(Color::new(0, 255, 0, 255)));
    }

    #[test]
    fn color_swatch_on_click() {
        let mut swatch = ColorSwatch::new(Color::new(255, 0, 0, 255));
        let clicked = Rc::new(Cell::new(false));
        let clicked2 = Rc::clone(&clicked);
        swatch.on_click(move || clicked2.set(true));
        swatch.set_rect(0, 0, 40, 40);
        let result = swatch.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
            button: MouseButton::Left,
            pressed: true,
            position: Point::new(10, 10),
            click_count: 1,
        }));
        assert_eq!(result, lws_core::event::EventResponse::Handled);
        assert!(clicked.get());
    }
}

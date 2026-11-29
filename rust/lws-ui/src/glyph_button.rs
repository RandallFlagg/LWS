//! GlyphButton control — a button displaying a glyph icon.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};

/// Glyph icon identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    ChevronUp,
    ChevronDown,
    DoubleChevronUp,
    DoubleChevronDown,
}

/// GlyphButton — a flat button showing a glyph icon.
pub struct GlyphButton {
    pub base: BaseControl,
    pub glyph: Glyph,
    pub tooltip: Option<String>,
    pub on_click: Option<Box<dyn FnMut()>>,
}

impl GlyphButton {
    pub fn new(glyph: Glyph) -> Self {
        Self {
            base: BaseControl::new(24, 24),
            glyph,
            tooltip: None,
            on_click: None,
        }
    }

    pub fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    pub fn on_click<F>(&mut self, f: F)
    where
        F: FnMut() + 'static,
    {
        self.on_click = Some(Box::new(f));
    }
}

impl Control for GlyphButton {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(24, 24)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(16, 16)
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
                    if let Some(ref mut f) = self.on_click {
                        f();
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
        let rect = lws_core::window_types::Rect::new(
            lws_core::window_types::Point::new(self.base.x, self.base.y),
            lws_core::window_types::LogicalSize::new(self.base.width, self.base.height),
        );
        let bg = lws_core::bitmap::Color::new(240, 240, 240, 255);
        let border = lws_core::bitmap::Color::new(128, 128, 128, 255);
        let icon_color = lws_core::bitmap::Color::new(0, 0, 0, 255);
        let _ = canvas.fill_rect(rect, bg);
        let _ = canvas.draw_rect(rect, border, 1.0);
        let cx = self.base.x + self.base.width / 2;
        let cy = self.base.y + self.base.height / 2;
        let size = (self.base.width.min(self.base.height) / 2).max(4);
        match self.glyph {
            Glyph::ChevronUp => {
                let _ = canvas.fill_rect(
                    lws_core::window_types::Rect::new(
                        lws_core::window_types::Point::new(cx - size / 2, cy - size / 2),
                        lws_core::window_types::LogicalSize::new(size, size),
                    ),
                    icon_color,
                );
            }
            Glyph::ChevronDown => {
                let _ = canvas.fill_rect(
                    lws_core::window_types::Rect::new(
                        lws_core::window_types::Point::new(cx - size / 2, cy - size / 2),
                        lws_core::window_types::LogicalSize::new(size, size),
                    ),
                    icon_color,
                );
            }
            Glyph::DoubleChevronUp => {
                let _ = canvas.fill_rect(
                    lws_core::window_types::Rect::new(
                        lws_core::window_types::Point::new(cx - size, cy - size / 2),
                        lws_core::window_types::LogicalSize::new(size, size),
                    ),
                    icon_color,
                );
                let _ = canvas.fill_rect(
                    lws_core::window_types::Rect::new(
                        lws_core::window_types::Point::new(cx, cy - size / 2),
                        lws_core::window_types::LogicalSize::new(size, size),
                    ),
                    icon_color,
                );
            }
            Glyph::DoubleChevronDown => {
                let _ = canvas.fill_rect(
                    lws_core::window_types::Rect::new(
                        lws_core::window_types::Point::new(cx - size, cy - size / 2),
                        lws_core::window_types::LogicalSize::new(size, size),
                    ),
                    icon_color,
                );
                let _ = canvas.fill_rect(
                    lws_core::window_types::Rect::new(
                        lws_core::window_types::Point::new(cx, cy - size / 2),
                        lws_core::window_types::LogicalSize::new(size, size),
                    ),
                    icon_color,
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

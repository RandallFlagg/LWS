//! GlyphButton control — a button displaying a glyph icon.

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
    pub on_click: Option<Box<dyn FnMut()>>,
}

impl GlyphButton {
    pub fn new(glyph: Glyph) -> Self {
        Self {
            base: BaseControl::new(24, 24),
            glyph,
            on_click: None,
        }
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

    fn paint(&self) {
        // GlyphButton rendering handled by canvas backend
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

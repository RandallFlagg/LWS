//! Base control trait and types.

use crate::canvas::Canvas;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::{KeyCode, MouseButton};
use lws_core::window_types::LogicalSize;

/// Phase of a text edit transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditPhase {
    #[default]
    Preview,
    Commit,
    Cancel,
}

/// Base trait for all UI controls.
pub trait Control {
    /// Returns the control's desired size.
    fn desired_size(&self) -> LogicalSize;

    /// Returns the minimum size.
    fn min_size(&self) -> LogicalSize;

    /// Sets the control's position and size.
    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32);

    /// Returns the control's current rect.
    fn rect(&self) -> (i32, i32, i32, i32);

    /// Handles an event. Returns `Handled` if the control consumed it.
    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse;

    /// Paint the control using the given canvas.
    fn paint(&self, canvas: &dyn Canvas);

    /// Returns whether the control is enabled.
    fn is_enabled(&self) -> bool;

    /// Sets whether the control is enabled.
    fn set_enabled(&mut self, enabled: bool);

    /// Returns whether the control is visible.
    fn is_visible(&self) -> bool;

    /// Sets whether the control is visible.
    fn set_visible(&mut self, visible: bool);

    /// Cancels any pending edit, firing EditPhase::Cancel. Returns false if the cancel was rejected.
    fn cancel_edit(&mut self) -> bool {
        true
    }
}

/// Control state flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlState {
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
}

/// Base control implementation with common state.
pub struct BaseControl {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub enabled: bool,
    pub visible: bool,
    pub state: ControlState,
}

impl BaseControl {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
            enabled: true,
            visible: true,
            state: ControlState::default(),
        }
    }
}

impl Control for BaseControl {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.width, self.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(0, 0)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }

    fn handle_event(&mut self, _event: &AnyEvent) -> EventResponse {
        EventResponse::Unhandled
    }

    fn paint(&self, _canvas: &dyn Canvas) {}

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn is_visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Default for BaseControl {
    fn default() -> Self {
        Self::new(100, 30)
    }
}

/// Button control.
pub struct Button {
    pub base: BaseControl,
    pub text: String,
    pub on_click: Option<Box<dyn FnMut()>>,
    pub flat: bool,
    pub size_to_content: bool,
    pub focus_loss_phase: EditPhase,
}

impl Button {
    pub fn new(text: &str) -> Self {
        Self {
            base: BaseControl::new(100, 30),
            text: text.to_string(),
            on_click: None,
            flat: false,
            size_to_content: false,
            focus_loss_phase: EditPhase::Commit,
        }
    }

    pub fn on_click<F>(&mut self, f: F)
    where
        F: FnMut() + 'static,
    {
        self.on_click = Some(Box::new(f));
    }

    pub fn set_flat(&mut self, flat: bool) {
        self.flat = flat;
    }

    pub fn set_size_to_content(&mut self, size_to_content: bool) {
        self.size_to_content = size_to_content;
    }

    pub fn set_focus_loss_phase(&mut self, phase: EditPhase) {
        self.focus_loss_phase = phase;
    }
}

impl Control for Button {
    fn desired_size(&self) -> LogicalSize {
        if self.size_to_content {
            LogicalSize::new(self.text.len() as i32 * 8 + 20, 30)
        } else {
            LogicalSize::new(self.base.width.max(self.text.len() as i32 * 8 + 20), 30)
        }
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 24)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::{FocusGained, FocusLost, MouseButtonEvent, MouseLeave, Paint};
        match event {
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: true,
                ..
            }) => {
                if self.base.enabled {
                    if let Some(ref mut f) = self.on_click {
                        f();
                    }
                }
                EventResponse::Handled
            }
            AnyEvent::Paint(_) => {
                // Paint is dispatched directly by UIHost::render(); see host.rs.
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        let rect = lws_core::window_types::Rect::new(
            lws_core::window_types::Point::new(self.base.x, self.base.y),
            lws_core::window_types::LogicalSize::new(self.base.width, self.base.height),
        );
        let bg = if self.flat {
            lws_core::bitmap::Color::new(255, 255, 255, 0)
        } else {
            lws_core::bitmap::Color::new(220, 220, 220, 255)
        };
        let border = if self.flat {
            lws_core::bitmap::Color::new(0, 0, 0, 0)
        } else {
            lws_core::bitmap::Color::new(128, 128, 128, 255)
        };
        let text_color = lws_core::bitmap::Color::new(0, 0, 0, 255);
        let _ = canvas.fill_rect(rect, bg);
        if self.base.width > 0 && self.base.height > 0 {
            let _ = canvas.draw_rect(rect, border, 1.0);
        }
        // Center text horizontally and vertically
        let text_w = self.text.len() as i32 * 6 + 4;
        let text_x = self.base.x + (self.base.width - text_w).max(0) / 2;
        let text_y = self.base.y + (self.base.height - 12).max(0) / 2 + 2;
        let _ = canvas.draw_text(
            &self.text,
            lws_core::window_types::Point::new(text_x, text_y),
            text_color,
            12.0,
        );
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

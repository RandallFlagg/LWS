//! Base control trait and types.

use lws_core::event::{
    AnyEvent, EventResponse, FocusGained, FocusLost, MouseButtonEvent, MouseLeave, Paint,
};
use lws_core::input::{KeyCode, MouseButton};
use lws_core::window_show_state::WindowShowState;
use lws_core::window_types::{LogicalSize, Point};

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

    /// Paint the control.
    fn paint(&self);

    /// Returns whether the control is enabled.
    fn is_enabled(&self) -> bool;

    /// Sets whether the control is enabled.
    fn set_enabled(&mut self, enabled: bool);

    /// Returns whether the control is visible.
    fn is_visible(&self) -> bool;

    /// Sets whether the control is visible.
    fn set_visible(&mut self, visible: bool);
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

    fn paint(&self) {}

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
}

impl Button {
    pub fn new(text: &str) -> Self {
        Self {
            base: BaseControl::new(100, 30),
            text: text.to_string(),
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

impl Control for Button {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.text.len() as i32 * 8 + 20, 30)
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
                if let Some(ref mut f) = self.on_click {
                    f();
                }
                EventResponse::Handled
            }
            AnyEvent::Paint(_) => {
                self.paint();
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self) {
        // Button rendering handled by canvas backend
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

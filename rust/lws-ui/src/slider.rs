//! Slider control — value selection along a track.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control, EditPhase};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::KeyCode;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Slider value display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SliderValueMode {
    #[default]
    Editable,
    ReadOnly,
}

/// Slider — selects a numeric value along a horizontal or vertical track.
pub struct Slider {
    pub min: f64,
    pub max: f64,
    pub value: f64,
    pub step: f64,
    pub horizontal: bool,
    pub dragging: bool,
    pub on_value_changed: Option<Box<dyn FnMut(f64)>>,
    pub on_edit: Option<Box<dyn FnMut(f64, EditPhase)>>,
    pub filled: bool,
    pub value_display: SliderValueMode,
    /// Control rect and state.
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub enabled: bool,
    pub visible: bool,
}

impl Slider {
    pub fn new(min: f64, max: f64, value: f64) -> Self {
        Self {
            min,
            max,
            value: value.clamp(min, max),
            step: 1.0,
            horizontal: true,
            dragging: false,
            on_value_changed: None,
            on_edit: None,
            filled: false,
            value_display: SliderValueMode::Editable,
            x: 0,
            y: 0,
            width: 150,
            height: 20,
            enabled: true,
            visible: true,
        }
    }

    pub fn set_value(&mut self, value: f64) {
        self.value = value.clamp(self.min, self.max);
        if let Some(ref mut f) = self.on_value_changed {
            f(self.value);
        }
    }

    pub fn set_step(&mut self, step: f64) {
        self.step = step;
    }

    pub fn set_range(&mut self, min: f64, max: f64) {
        self.min = min;
        self.max = max;
        self.value = self.value.clamp(min, max);
    }

    pub fn set_value_display(&mut self, mode: SliderValueMode) {
        self.value_display = mode;
    }

    /// Sets a callback invoked when the value changes due to user interaction,
    /// matching C++ `OnEdit(double value, EditPhase)`. The value is clamped 0.0..=1.0 ratio.
    pub fn on_edit<F>(&mut self, f: F)
    where
        F: FnMut(f64, EditPhase) + 'static,
    {
        self.on_edit = Some(Box::new(f));
    }

    /// Sets the value from user interaction, firing both `on_value_changed` and `on_edit`.
    pub fn set_value_from_user(&mut self, value: f64) {
        let clamped = value.clamp(self.min, self.max);
        if clamped != self.value {
            self.value = clamped;
            if let Some(ref mut f) = self.on_value_changed {
                f(self.value);
            }
            if let Some(ref mut f) = self.on_edit {
                let range = (self.max - self.min).max(0.0001);
                let ratio = ((self.value - self.min) / range).clamp(0.0, 1.0);
                f(ratio, EditPhase::Preview);
            }
        }
    }

    /// Notifies `on_edit` with `EditPhase::Commit` after a user interaction ends.
    pub fn commit_edit(&mut self) {
        if let Some(ref mut f) = self.on_edit {
            let range = (self.max - self.min).max(0.0001);
            let ratio = ((self.value - self.min) / range).clamp(0.0, 1.0);
            f(ratio, EditPhase::Commit);
        }
    }

    pub fn increment(&mut self) {
        self.set_value(self.value + self.step);
    }

    pub fn decrement(&mut self) {
        self.set_value(self.value - self.step);
    }

    pub fn handle_key(&mut self, key: KeyCode) -> EventResponse {
        match key {
            KeyCode::Left | KeyCode::Down => {
                if self.horizontal {
                    self.decrement();
                } else {
                    self.decrement();
                }
                EventResponse::Handled
            }
            KeyCode::Right | KeyCode::Up => {
                if self.horizontal {
                    self.increment();
                } else {
                    self.increment();
                }
                EventResponse::Handled
            }
            KeyCode::Home => {
                self.set_value(self.min);
                EventResponse::Handled
            }
            KeyCode::End => {
                self.set_value(self.max);
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }

    pub fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::{KeyDown, KeyUp};
        match event {
            AnyEvent::KeyDown(KeyDown { key, .. }) => self.handle_key(*key),
            AnyEvent::KeyUp(KeyUp { key, .. }) => self.handle_key(*key),
            _ => EventResponse::Unhandled,
        }
    }
}

impl Default for Slider {
    fn default() -> Self {
        Self::new(0.0, 100.0, 50.0)
    }
}

impl Control for Slider {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.width, self.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 16)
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

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::{KeyDown, KeyUp, MouseButtonEvent};
        use lws_core::input::MouseButton;
        match event {
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: true,
                position: Point { x, y },
                ..
            }) => {
                if self.enabled && self.visible {
                    self.dragging = true;
                    let track_x = if self.horizontal { *x } else { *y };
                    let track_start = if self.horizontal { self.x } else { self.y };
                    let track_size = if self.horizontal {
                        self.width
                    } else {
                        self.height
                    };
                    let t =
                        ((track_x - track_start) as f64 / track_size.max(1) as f64).clamp(0.0, 1.0);
                    self.set_value_from_user(self.min + t * (self.max - self.min));
                    EventResponse::Handled
                } else {
                    EventResponse::Unhandled
                }
            }
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: false,
                ..
            }) => {
                self.dragging = false;
                self.commit_edit();
                EventResponse::Handled
            }
            AnyEvent::KeyDown(KeyDown { key, .. }) => self.handle_key(*key),
            AnyEvent::KeyUp(KeyUp { key, .. }) => self.handle_key(*key),
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.visible {
            return;
        }
        let track_color = Color::new(200, 200, 200, 255);
        let thumb_color = Color::new(0, 120, 215, 255);
        let border_color = Color::new(128, 128, 128, 255);
        let text_color = Color::new(0, 0, 0, 255);
        let fill_color = Color::new(0, 120, 215, 255);

        if self.horizontal {
            let track_rect = Rect::new(
                Point::new(self.x, self.y + self.height / 2 - 2),
                LogicalSize::new(self.width, 4),
            );
            let _ = canvas.fill_rect(track_rect, track_color);
            let t = (self.value - self.min) / (self.max - self.min).max(0.0001);
            let fill_w = (t * self.width as f64) as i32;
            if self.filled {
                let fill_rect = Rect::new(
                    Point::new(self.x, self.y + self.height / 2 - 2),
                    LogicalSize::new(fill_w, 4),
                );
                let _ = canvas.fill_rect(fill_rect, fill_color);
            }
            let thumb_x = self.x + fill_w;
            let thumb_rect = Rect::new(
                Point::new(thumb_x.saturating_sub(6), self.y),
                LogicalSize::new(12, self.height),
            );
            let _ = canvas.fill_rect(thumb_rect, thumb_color);
            let _ = canvas.draw_rect(thumb_rect, border_color, 1.0);
            if self.value_display == SliderValueMode::Editable {
                let label = format!("{:.1}", self.value);
                let _ = canvas.draw_text(
                    &label,
                    Point::new(self.x + self.width / 2 - 12, self.y + self.height + 4),
                    text_color,
                    10.0,
                );
            }
        } else {
            let track_rect = Rect::new(
                Point::new(self.x + self.width / 2 - 2, self.y),
                LogicalSize::new(4, self.height),
            );
            let _ = canvas.fill_rect(track_rect, track_color);
            let t = (self.value - self.min) / (self.max - self.min).max(0.0001);
            let fill_h = (t * self.height as f64) as i32;
            if self.filled {
                let fill_rect = Rect::new(
                    Point::new(self.x + self.width / 2 - 2, self.y + self.height - fill_h),
                    LogicalSize::new(4, fill_h),
                );
                let _ = canvas.fill_rect(fill_rect, fill_color);
            }
            let thumb_y = self.y + self.height - fill_h;
            let thumb_rect = Rect::new(
                Point::new(self.x, thumb_y.saturating_sub(6)),
                LogicalSize::new(self.width, 12),
            );
            let _ = canvas.fill_rect(thumb_rect, thumb_color);
            let _ = canvas.draw_rect(thumb_rect, border_color, 1.0);
            if self.value_display == SliderValueMode::Editable {
                let label = format!("{:.1}", self.value);
                let _ = canvas.draw_text(
                    &label,
                    Point::new(self.x + self.width + 4, self.y + self.height / 2 - 6),
                    text_color,
                    10.0,
                );
            }
        }
    }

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

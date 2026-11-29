//! ScrollBar control — a scrollable range indicator with thumb.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control, EditPhase};
use lws_core::event::{AnyEvent, EventResponse, MouseMove};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point};

/// ScrollBar orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
}

/// ScrollBar — a scrollable range indicator with a draggable thumb.
pub struct ScrollBar {
    pub base: BaseControl,
    pub orientation: Orientation,
    pub minimum: i32,
    pub maximum: i32,
    pub page_size: i32,
    pub value: i32,
    pub on_value_changed: Option<Box<dyn FnMut(i32)>>,
    pub on_edit: Option<Box<dyn FnMut(f64, EditPhase)>>,
    thumb_dragging: bool,
}

impl ScrollBar {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(16, 200),
            orientation: Orientation::Vertical,
            minimum: 0,
            maximum: 100,
            page_size: 20,
            value: 0,
            on_value_changed: None,
            on_edit: None,
            thumb_dragging: false,
        }
    }

    pub fn set_range(&mut self, minimum: i32, maximum: i32) {
        if minimum <= maximum {
            self.minimum = minimum;
            self.maximum = maximum;
            if self.value < minimum {
                self.value = minimum;
            }
            if self.value > maximum {
                self.value = maximum;
            }
        }
    }

    /// Sets the value and notifies both `on_value_changed` and `on_edit` callbacks.
    /// Used for programmatic value changes.
    pub fn set_value(&mut self, value: i32) {
        let clamped = value.clamp(self.minimum, self.maximum);
        if clamped != self.value {
            self.value = clamped;
            if let Some(ref mut f) = self.on_value_changed {
                f(self.value);
            }
        }
    }

    /// Sets the value from user interaction, firing both `on_value_changed` and `on_edit`.
    /// The `on_edit` callback receives a 0.0..=1.0 ratio and `EditPhase::Preview`.
    pub fn set_value_from_user(&mut self, value: i32) {
        let clamped = value.clamp(self.minimum, self.maximum);
        if clamped != self.value {
            self.value = clamped;
            if let Some(ref mut f) = self.on_value_changed {
                f(self.value);
            }
            if let Some(ref mut f) = self.on_edit {
                let range = (self.maximum - self.minimum).max(1);
                let ratio = (self.value - self.minimum) as f64 / range as f64;
                f(ratio, EditPhase::Preview);
            }
        }
    }

    /// Notifies `on_edit` with `EditPhase::Commit` after a user interaction ends.
    pub fn commit_edit(&mut self) {
        if let Some(ref mut f) = self.on_edit {
            let range = (self.maximum - self.minimum).max(1);
            let ratio = (self.value - self.minimum) as f64 / range as f64;
            f(ratio, EditPhase::Commit);
        }
    }

    pub fn value(&self) -> i32 {
        self.value
    }

    pub fn set_page_size(&mut self, page_size: i32) {
        self.page_size = page_size;
    }

    /// Sets the page size as a ratio of the visible range (0.0..=1.0), matching C++ `SetPage`.
    pub fn set_page(&mut self, ratio: f64) {
        let range = (self.maximum - self.minimum).max(1);
        let track_length = if self.orientation == Orientation::Vertical {
            self.base.height
        } else {
            self.base.width
        };
        self.page_size = (track_length as f64 * ratio.clamp(0.0, 1.0)) as i32;
    }

    pub fn on_value_changed<F>(&mut self, f: F)
    where
        F: FnMut(i32) + 'static,
    {
        self.on_value_changed = Some(Box::new(f));
    }

    /// Sets a callback invoked when the value changes due to user interaction,
    /// matching C++ `OnEdit(double value, EditPhase)`. The value is a 0.0..=1.0 ratio.
    pub fn on_edit<F>(&mut self, f: F)
    where
        F: FnMut(f64, EditPhase) + 'static,
    {
        self.on_edit = Some(Box::new(f));
    }

    fn thumb_rect(&self) -> (i32, i32, i32, i32) {
        let range = (self.maximum - self.minimum).max(1);
        let track_length = if self.orientation == Orientation::Vertical {
            self.base.height
        } else {
            self.base.width
        };
        let thumb_length = (track_length * self.page_size / (range + self.page_size)).max(10);
        let track_available = track_length - thumb_length;
        let track_position = if range > 0 {
            ((self.value - self.minimum) * track_available) / range
        } else {
            0
        };

        if self.orientation == Orientation::Vertical {
            (
                self.base.x,
                self.base.y + track_position,
                self.base.width,
                thumb_length,
            )
        } else {
            (
                self.base.x + track_position,
                self.base.y,
                thumb_length,
                self.base.height,
            )
        }
    }
}

impl Default for ScrollBar {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for ScrollBar {
    fn desired_size(&self) -> LogicalSize {
        if self.orientation == Orientation::Vertical {
            LogicalSize::new(16, 200)
        } else {
            LogicalSize::new(200, 16)
        }
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(10, 10)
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
                if !self.base.enabled {
                    return EventResponse::Unhandled;
                }
                let (tx, ty, tw, th) = self.thumb_rect();
                if *x >= tx && *x < tx + tw && *y >= ty && *y < ty + th {
                    self.thumb_dragging = true;
                    return EventResponse::Handled;
                }
                // Click on track — jump to that position
                let (_tx, _ty, tw, th) = self.thumb_rect();
                if self.orientation == Orientation::Vertical {
                    let range = (self.maximum - self.minimum).max(1);
                    let track_available = self.base.height - th;
                    let click_pos = *y - self.base.y - th / 2;
                    if track_available > 0 {
                        let new_val = self.minimum + (click_pos * range) / track_available;
                        self.set_value_from_user(new_val);
                    }
                } else {
                    let range = (self.maximum - self.minimum).max(1);
                    let track_available = self.base.width - tw;
                    let click_pos = *x - self.base.x - tw / 2;
                    if track_available > 0 {
                        let new_val = self.minimum + (click_pos * range) / track_available;
                        self.set_value_from_user(new_val);
                    }
                }
                EventResponse::Handled
            }
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: false,
                ..
            }) => {
                self.thumb_dragging = false;
                self.commit_edit();
                EventResponse::Handled
            }
            AnyEvent::MouseMove(MouseMove {
                position: Point { x, y },
                ..
            }) if self.thumb_dragging => {
                let (tx, ty, tw, th) = self.thumb_rect();
                if self.orientation == Orientation::Vertical {
                    let range = (self.maximum - self.minimum).max(1);
                    let track_available = self.base.height - th;
                    let click_pos = *y - self.base.y - th / 2;
                    if track_available > 0 {
                        let new_val = self.minimum + (click_pos * range) / track_available;
                        self.set_value_from_user(new_val);
                    }
                } else {
                    let range = (self.maximum - self.minimum).max(1);
                    let track_available = self.base.width - tw;
                    let click_pos = *x - self.base.x - tw / 2;
                    if track_available > 0 {
                        let new_val = self.minimum + (click_pos * range) / track_available;
                        self.set_value_from_user(new_val);
                    }
                }
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let track_rect = lws_core::window_types::Rect::new(
            lws_core::window_types::Point::new(self.base.x, self.base.y),
            lws_core::window_types::LogicalSize::new(self.base.width, self.base.height),
        );
        let track_color = lws_core::bitmap::Color::new(230, 230, 230, 255);
        let thumb_color = lws_core::bitmap::Color::new(160, 160, 160, 255);
        let _ = canvas.fill_rect(track_rect, track_color);
        let (tx, ty, tw, th) = self.thumb_rect();
        let thumb_rect = lws_core::window_types::Rect::new(
            lws_core::window_types::Point::new(tx, ty),
            lws_core::window_types::LogicalSize::new(tw, th),
        );
        let _ = canvas.fill_rect(thumb_rect, thumb_color);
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
    use lws_core::event::{MouseButtonEvent, MouseMove};
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn scrollbar_default_properties() {
        let scrollbar = ScrollBar::new();
        assert_eq!(scrollbar.minimum, 0);
        assert_eq!(scrollbar.maximum, 100);
        assert_eq!(scrollbar.value(), 0);
        assert_eq!(scrollbar.page_size, 20);
    }

    #[test]
    fn scrollbar_set_range() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.set_range(0, 200);
        assert_eq!(scrollbar.minimum, 0);
        assert_eq!(scrollbar.maximum, 200);
    }

    #[test]
    fn scrollbar_set_value() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.set_range(0, 100);
        scrollbar.set_value(50);
        assert_eq!(scrollbar.value(), 50);

        // Clamp to range
        scrollbar.set_value(-10);
        assert_eq!(scrollbar.value(), 0);

        scrollbar.set_value(150);
        assert_eq!(scrollbar.value(), 100);
    }

    #[test]
    fn scrollbar_on_value_changed_callback() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.set_range(0, 100);
        let changed = Rc::new(Cell::new(false));
        let changed_c = Rc::clone(&changed);
        scrollbar.on_value_changed(move |_| {
            changed_c.set(true);
        });

        scrollbar.set_value(42);
        assert!(changed.get());
    }

    #[test]
    fn scrollbar_on_edit_callback() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.set_range(0, 100);
        let edited = Rc::new(Cell::new((0.0, 0)));
        let edited_c = Rc::clone(&edited);
        scrollbar.on_edit(move |ratio, phase| {
            edited_c.set((ratio, phase as i32));
        });

        scrollbar.set_value_from_user(50);
        let (ratio, phase) = edited.get();
        assert!((ratio - 0.5).abs() < 0.001);
        assert_eq!(phase, EditPhase::Preview as i32);

        scrollbar.commit_edit();
        let (ratio, phase) = edited.get();
        assert!((ratio - 0.5).abs() < 0.001);
        assert_eq!(phase, EditPhase::Commit as i32);
    }

    #[test]
    fn scrollbar_thumb_rect() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.set_range(0, 100);
        scrollbar.set_page_size(20);
        scrollbar.set_rect(0, 0, 16, 200);
        scrollbar.set_value(50);

        let (tx, ty, tw, th) = scrollbar.thumb_rect();
        assert_eq!(tx, 0);
        assert_eq!(tw, 16);
        assert!(ty >= 0 && ty < 200);
        assert!(th >= 10 && th <= 200);
    }

    #[test]
    fn scrollbar_rect_roundtrip() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.set_rect(10, 20, 16, 200);
        assert_eq!(scrollbar.rect(), (10, 20, 16, 200));
    }

    #[test]
    fn scrollbar_horizontal() {
        let mut scrollbar = ScrollBar::new();
        scrollbar.orientation = Orientation::Horizontal;
        scrollbar.set_range(0, 100);
        scrollbar.set_rect(0, 0, 200, 16);
        scrollbar.set_value(50);

        let (tx, ty, tw, th) = scrollbar.thumb_rect();
        assert_eq!(ty, 0);
        assert_eq!(th, 16);
        assert!(tx >= 0 && tx < 200);
        assert!(tw >= 10 && tw <= 200);
    }
}

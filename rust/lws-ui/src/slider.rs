//! Slider control — value selection along a track.

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::KeyCode;

/// Slider — selects a numeric value along a horizontal or vertical track.
pub struct Slider {
    pub min: f64,
    pub max: f64,
    pub value: f64,
    pub step: f64,
    pub horizontal: bool,
    pub dragging: bool,
    pub on_value_changed: Option<Box<dyn FnMut(f64)>>,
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

//! Unit tests for RadioButton control.

#![allow(warnings)]

use lws_core::event::{AnyEvent, MouseButtonEvent};
use lws_core::input::MouseButton;
use lws_core::window_types::Point;
use lws_ui::control::Control;
use lws_ui::radio_button::RadioButton;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn radio_button_default_properties() {
    let radio = RadioButton::new("Option A", "group1");
    assert_eq!(radio.text, "Option A");
    assert_eq!(radio.group, "group1");
    assert!(!radio.is_selected());
    assert!(radio.base.enabled);
}

#[test]
fn radio_button_select_on_click() {
    let mut radio = RadioButton::new("Option A", "group1");
    radio.set_rect(0, 0, 20, 20);
    assert!(!radio.is_selected());
    radio.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(radio.is_selected());
}

#[test]
fn radio_button_already_selected_ignores_click() {
    let mut radio = RadioButton::new("Option A", "group1");
    radio.set_rect(0, 0, 20, 20);
    radio.set_selected(true);
    radio.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(radio.is_selected());
}

#[test]
fn radio_button_on_select_callback() {
    let mut radio = RadioButton::new("Option A", "group1");
    radio.set_rect(0, 0, 20, 20);
    let selected = Rc::new(Cell::new(false));
    let selected_c = Rc::clone(&selected);
    radio.on_select(move |is_selected| {
        assert!(is_selected);
        selected_c.set(true);
    });
    radio.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(selected.get());
}

#[test]
fn radio_button_disabled_ignores_click() {
    let mut radio = RadioButton::new("Option A", "group1");
    radio.set_rect(0, 0, 20, 20);
    radio.set_enabled(false);
    radio.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(!radio.is_selected());
}

#[test]
fn radio_button_click_outside_bounds() {
    let mut radio = RadioButton::new("Option A", "group1");
    radio.set_rect(0, 0, 20, 20);
    radio.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(50, 50),
        click_count: 1,
    }));
    assert!(!radio.is_selected());
}

#[test]
fn radio_button_set_selected() {
    let mut radio = RadioButton::new("Option A", "group1");
    radio.set_selected(true);
    assert!(radio.is_selected());
    radio.set_selected(false);
    assert!(!radio.is_selected());
}

#[test]
fn radio_button_rect_roundtrip() {
    let mut radio = RadioButton::new("Test", "group");
    radio.set_rect(5, 6, 7, 8);
    assert_eq!(radio.rect(), (5, 6, 7, 8));
}

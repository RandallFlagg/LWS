//! Unit tests for CheckBox control.

#![allow(warnings)]

use lws_core::event::{AnyEvent, MouseButtonEvent};
use lws_core::input::MouseButton;
use lws_core::window_types::Point;
use lws_ui::checkbox::CheckBox;
use lws_ui::control::Control;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn checkbox_default_properties() {
    let checkbox = CheckBox::new("Agree");
    assert_eq!(checkbox.text, "Agree");
    assert!(!checkbox.is_checked());
    assert!(checkbox.base.enabled);
}

#[test]
fn checkbox_toggle_on_click() {
    let mut checkbox = CheckBox::new("Agree");
    checkbox.set_rect(0, 0, 20, 20);
    assert!(!checkbox.is_checked());
    checkbox.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(checkbox.is_checked());
    checkbox.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(!checkbox.is_checked());
}

#[test]
fn checkbox_on_toggle_callback() {
    let mut checkbox = CheckBox::new("Agree");
    checkbox.set_rect(0, 0, 20, 20);
    let toggled = Rc::new(Cell::new(false));
    let toggled_c = Rc::clone(&toggled);
    checkbox.on_toggle(move |checked| {
        assert!(checked);
        toggled_c.set(true);
    });
    checkbox.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(toggled.get());
}

#[test]
fn checkbox_disabled_ignores_click() {
    let mut checkbox = CheckBox::new("Agree");
    checkbox.set_rect(0, 0, 20, 20);
    checkbox.set_enabled(false);
    checkbox.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(5, 5),
        click_count: 1,
    }));
    assert!(!checkbox.is_checked());
}

#[test]
fn checkbox_click_outside_bounds() {
    let mut checkbox = CheckBox::new("Agree");
    checkbox.set_rect(0, 0, 20, 20);
    checkbox.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(50, 50),
        click_count: 1,
    }));
    assert!(!checkbox.is_checked());
}

#[test]
fn checkbox_set_checked() {
    let mut checkbox = CheckBox::new("Agree");
    checkbox.set_checked(true);
    assert!(checkbox.is_checked());
    checkbox.set_checked(false);
    assert!(!checkbox.is_checked());
}

#[test]
fn checkbox_rect_roundtrip() {
    let mut checkbox = CheckBox::new("Test");
    checkbox.set_rect(5, 6, 7, 8);
    assert_eq!(checkbox.rect(), (5, 6, 7, 8));
}

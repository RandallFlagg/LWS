//! Unit tests for lws-ui controls (mirrors C++ control tests).

#![allow(warnings)]

use lws_core::event::{AnyEvent, MouseButtonEvent};
use lws_core::input::MouseButton;
use lws_core::window_types::Point;
use lws_ui::control::{BaseControl, Button, Control, ControlState};
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn button_default_properties() {
    let button = Button::new("Click");
    assert_eq!(button.text, "Click");
    assert!(button.base.enabled);
    assert!(button.base.visible);
    assert_eq!(button.base.state, ControlState::default());
}

#[test]
fn button_click_invokes_callback() {
    let mut button = Button::new("Click");
    let clicked = Rc::new(Cell::new(false));
    let clicked_c = Rc::clone(&clicked);
    button.on_click(move || {
        clicked_c.set(true);
    });
    button.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(0, 0),
        click_count: 1,
    }));
    assert!(clicked.get());
}

#[test]
fn button_set_enabled_disables_click() {
    let mut button = Button::new("Click");
    let clicked = Rc::new(Cell::new(false));
    let clicked_c = Rc::clone(&clicked);
    button.on_click(move || {
        clicked_c.set(true);
    });
    button.set_enabled(false);
    button.handle_event(&AnyEvent::MouseButton(MouseButtonEvent {
        button: MouseButton::Left,
        pressed: true,
        position: Point::new(0, 0),
        click_count: 1,
    }));
    assert!(!clicked.get());
}

#[test]
fn button_rect_roundtrip() {
    let mut button = Button::new("Click");
    button.set_rect(10, 20, 100, 30);
    assert_eq!(button.rect(), (10, 20, 100, 30));
}

#[test]
fn button_desired_size() {
    let button = Button::new("Hello");
    let size = button.desired_size();
    assert!(size.x > 0);
    assert_eq!(size.y, 30);
}

#[test]
fn base_control_defaults() {
    let base = BaseControl::new(50, 50);
    assert_eq!(base.width, 50);
    assert_eq!(base.height, 50);
    assert!(base.enabled);
    assert!(base.visible);
    assert_eq!(base.state, ControlState::default());
}

#[test]
fn base_control_rect() {
    let mut base = BaseControl::new(0, 0);
    base.set_rect(5, 6, 7, 8);
    assert_eq!(base.rect(), (5, 6, 7, 8));
    assert_eq!(
        base.desired_size(),
        lws_core::window_types::LogicalSize::new(7, 8)
    );
}

#[test]
fn base_control_default_constructor() {
    let base = BaseControl::default();
    assert_eq!(base.width, 100);
    assert_eq!(base.height, 30);
}

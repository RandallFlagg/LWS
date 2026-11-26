//! Unit tests for lws-ui Slider (mirrors C++ slider tests).

#![allow(warnings)]

use lws_core::event::EventResponse;
use lws_core::input::KeyCode;
use lws_ui::slider::Slider;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn slider_default_range_and_value() {
    let slider = Slider::new(0.0, 100.0, 50.0);
    assert_eq!(slider.min, 0.0);
    assert_eq!(slider.max, 100.0);
    assert_eq!(slider.value, 50.0);
    assert_eq!(slider.step, 1.0);
    assert!(slider.horizontal);
    assert!(!slider.dragging);
}

#[test]
fn slider_default_constructor() {
    let slider = Slider::default();
    assert_eq!(slider.min, 0.0);
    assert_eq!(slider.max, 100.0);
    assert_eq!(slider.value, 50.0);
}

#[test]
fn slider_clamps_initial_value() {
    let slider = Slider::new(0.0, 10.0, -5.0);
    assert_eq!(slider.value, 0.0);
    let slider = Slider::new(0.0, 10.0, 15.0);
    assert_eq!(slider.value, 10.0);
}

#[test]
fn slider_set_value_clamps() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    slider.set_value(25.0);
    assert_eq!(slider.value, 25.0);
    slider.set_value(-10.0);
    assert_eq!(slider.value, 0.0);
    slider.set_value(200.0);
    assert_eq!(slider.value, 100.0);
}

#[test]
fn slider_set_step() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    slider.set_step(5.0);
    assert_eq!(slider.step, 5.0);
}

#[test]
fn slider_set_range_clamps_value() {
    let mut slider = Slider::new(0.0, 100.0, 80.0);
    slider.set_range(0.0, 50.0);
    assert_eq!(slider.min, 0.0);
    assert_eq!(slider.max, 50.0);
    assert_eq!(slider.value, 50.0);
}

#[test]
fn slider_increment_decrement() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    slider.increment();
    assert_eq!(slider.value, 51.0);
    slider.decrement();
    assert_eq!(slider.value, 50.0);
}

#[test]
fn slider_increment_respects_max() {
    let mut slider = Slider::new(0.0, 10.0, 10.0);
    slider.increment();
    assert_eq!(slider.value, 10.0);
}

#[test]
fn slider_decrement_respects_min() {
    let mut slider = Slider::new(0.0, 10.0, 0.0);
    slider.decrement();
    assert_eq!(slider.value, 0.0);
}

#[test]
fn slider_handle_key_left_down() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    assert_eq!(slider.handle_key(KeyCode::Left), EventResponse::Handled);
    assert_eq!(slider.value, 49.0);
}

#[test]
fn slider_handle_key_right_up() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    assert_eq!(slider.handle_key(KeyCode::Right), EventResponse::Handled);
    assert_eq!(slider.value, 51.0);
    assert_eq!(slider.handle_key(KeyCode::Up), EventResponse::Handled);
    assert_eq!(slider.value, 52.0);
}

#[test]
fn slider_handle_key_home_end() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    assert_eq!(slider.handle_key(KeyCode::Home), EventResponse::Handled);
    assert_eq!(slider.value, 0.0);
    assert_eq!(slider.handle_key(KeyCode::End), EventResponse::Handled);
    assert_eq!(slider.value, 100.0);
}

#[test]
fn slider_handle_key_unknown() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    assert_eq!(slider.handle_key(KeyCode::KeyA), EventResponse::Unhandled);
    assert_eq!(slider.value, 50.0);
}

#[test]
fn slider_on_value_changed() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    let values = Rc::new(RefCell::new(Vec::new()));
    let values_c = Rc::clone(&values);
    slider.on_value_changed = Some(Box::new(move |v| {
        values_c.borrow_mut().push(v);
    }));
    slider.set_value(75.0);
    assert_eq!(*values.borrow(), vec![75.0]);
    slider.increment();
    assert_eq!(*values.borrow(), vec![75.0, 76.0]);
}

#[test]
fn slider_vertical_keys_same_direction() {
    let mut slider = Slider::new(0.0, 100.0, 50.0);
    slider.horizontal = false;
    assert_eq!(slider.handle_key(KeyCode::Left), EventResponse::Handled);
    assert_eq!(slider.value, 49.0);
    assert_eq!(slider.handle_key(KeyCode::Right), EventResponse::Handled);
    assert_eq!(slider.value, 50.0);
}

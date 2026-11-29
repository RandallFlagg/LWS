//! Unit tests for Label control.

#![allow(warnings)]

use lws_core::event::AnyEvent;
use lws_core::window_types::LogicalSize;
use lws_ui::canvas::FontRole;
use lws_ui::control::Control;
use lws_ui::label::Label;

#[test]
fn label_default_properties() {
    let label = Label::new("Hello");
    assert_eq!(label.text, "Hello");
    assert!(label.base.enabled);
    assert!(label.base.visible);
}

#[test]
fn label_set_text_updates_size() {
    let mut label = Label::new("Hi");
    let old_width = label.base.width;
    label.set_text("Hello, World!");
    assert_eq!(label.text, "Hello, World!");
    assert!(label.base.width > old_width);
}

#[test]
fn label_rect_roundtrip() {
    let mut label = Label::new("Test");
    label.set_rect(10, 20, 100, 30);
    assert_eq!(label.rect(), (10, 20, 100, 30));
}

#[test]
fn label_desired_size() {
    let label = Label::new("Hello");
    let size = label.desired_size();
    assert_eq!(size.y, 20);
    assert!(size.x > 0);
}

#[test]
fn label_enabled_toggle() {
    let mut label = Label::new("Test");
    label.set_enabled(false);
    assert!(!label.is_enabled());
    label.set_enabled(true);
    assert!(label.is_enabled());
}

#[test]
fn label_visible_toggle() {
    let mut label = Label::new("Test");
    label.set_visible(false);
    assert!(!label.is_visible());
    label.set_visible(true);
    assert!(label.is_visible());
}

#[test]
fn label_unhandled_events() {
    let mut label = Label::new("Test");
    assert_eq!(
        label.handle_event(&AnyEvent::Paint(lws_core::event::Paint)),
        lws_core::event::EventResponse::Unhandled
    );
}

#[test]
fn label_wrap_toggle() {
    let mut label = Label::new("Test");
    assert!(!label.wrap);
    label.set_wrap(true);
    assert!(label.wrap);
}

#[test]
fn label_font_role() {
    let mut label = Label::new("Test");
    assert_eq!(label.font_role, FontRole::Body);
    label.set_font_role(FontRole::Heading);
    assert_eq!(label.font_role, FontRole::Heading);
    label.set_font_role(FontRole::Small);
    assert_eq!(label.font_role, FontRole::Small);
}

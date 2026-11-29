//! Unit tests for lws-ui layout panels (mirrors C++ layout tests).

#![allow(warnings)]

use lws_core::window_types::LogicalSize;
use lws_ui::control::Control;
use lws_ui::layout::{DockPanel, FlowPanel, Panel, SplitPanel, StackPanel};

#[test]
fn panel_add_child_and_rect() {
    let mut panel = Panel::new();
    panel.set_rect(0, 0, 200, 100);
    assert_eq!(panel.rect(), (0, 0, 200, 100));
    assert_eq!(panel.children.len(), 0);
}

#[test]
fn panel_layout_stacks_children_vertically() {
    let mut panel = Panel::new();
    panel.set_rect(0, 0, 200, 100);
    let btn1 = Button::new("A");
    let btn2 = Button::new("B");
    panel.add_child(Box::new(btn1));
    panel.add_child(Box::new(btn2));
    panel.layout();
    assert_eq!(panel.children[0].rect(), (0, 0, 200, 30));
    assert_eq!(panel.children[1].rect(), (0, 30, 200, 30));
}

#[test]
fn stack_panel_vertical_default() {
    let mut stack = StackPanel::new();
    stack.set_rect(0, 0, 100, 100);
    stack.add_child(Box::new(Button::new("A")));
    stack.add_child(Box::new(Button::new("B")));
    stack.layout();
    assert_eq!(stack.base.children[0].rect(), (0, 0, 100, 30));
    assert_eq!(stack.base.children[1].rect(), (0, 30, 100, 30));
}

#[test]
fn stack_panel_horizontal() {
    let mut stack = StackPanel::new();
    stack.vertical = false;
    stack.set_rect(0, 0, 100, 100);
    let mut btn_a = Button::new("A");
    btn_a.set_size_to_content(true);
    let mut btn_b = Button::new("B");
    btn_b.set_size_to_content(true);
    stack.add_child(Box::new(btn_a));
    stack.add_child(Box::new(btn_b));
    stack.layout();
    assert_eq!(stack.base.children[0].rect(), (0, 0, 28, 100));
    assert_eq!(stack.base.children[1].rect(), (28, 0, 28, 100));
}

#[test]
fn dock_panel_last_child_fills() {
    let mut dock = DockPanel::new();
    dock.set_rect(0, 0, 200, 100);
    dock.add_child(Box::new(Button::new("Top")));
    dock.add_child(Box::new(Button::new("Fill")));
    dock.layout();
    assert_eq!(dock.base.children[0].rect(), (0, 0, 200, 30));
    assert_eq!(dock.base.children[1].rect(), (0, 30, 200, 70));
}

#[test]
fn flow_panel_wraps_children() {
    let mut flow = FlowPanel::new();
    flow.set_rect(0, 0, 60, 100);
    let mut btn_a = Button::new("A");
    btn_a.set_size_to_content(true);
    let mut btn_b = Button::new("B");
    btn_b.set_size_to_content(true);
    let mut btn_c = Button::new("C");
    btn_c.set_size_to_content(true);
    flow.base.add_child(Box::new(btn_a));
    flow.base.add_child(Box::new(btn_b));
    flow.base.add_child(Box::new(btn_c));
    flow.layout();
    assert!(flow.base.children[0].rect().1 == flow.base.children[1].rect().1);
    assert!(flow.base.children[2].rect().1 > flow.base.children[0].rect().1);
}

#[test]
fn split_panel_vertical_layout() {
    let mut split = SplitPanel::new();
    split.set_rect(0, 0, 200, 100);
    split.set_first(Box::new(Button::new("First")));
    split.set_second(Box::new(Button::new("Second")));
    split.layout();
    assert_eq!(split.first.as_ref().unwrap().rect(), (0, 0, 98, 100));
    assert_eq!(split.second.as_ref().unwrap().rect(), (102, 0, 98, 100));
}

#[test]
fn split_panel_horizontal_layout() {
    let mut split = SplitPanel::new();
    split.vertical = false;
    split.set_rect(0, 0, 200, 100);
    split.set_first(Box::new(Button::new("First")));
    split.set_second(Box::new(Button::new("Second")));
    split.layout();
    assert_eq!(split.first.as_ref().unwrap().rect(), (0, 0, 200, 48));
    assert_eq!(split.second.as_ref().unwrap().rect(), (0, 52, 200, 48));
}

#[test]
fn split_panel_set_divider_size() {
    let mut split = SplitPanel::new();
    assert_eq!(split.divider_size, 4);
    split.set_divider_size(10);
    assert_eq!(split.divider_size, 10);
}

#[test]
fn split_panel_reset() {
    let mut split = SplitPanel::new();
    split.set_ratio(0.8);
    split.set_minimum_sizes(200, 150);
    split.set_divider_size(12);
    split.reset();
    assert_eq!(split.ratio, 0.5);
    assert_eq!(split.divider_position, 100);
    assert_eq!(split.minimum_sizes, (0, 0));
    assert_eq!(split.divider_size, 4);
}

use lws_ui::control::Button;

#[test]
fn panel_desired_size_and_children() {
    let mut panel = Panel::new();
    assert_eq!(panel.children.len(), 0);
    panel.add_child(Box::new(Button::new("X")));
    assert_eq!(panel.children.len(), 1);
    let size = panel.children[0].desired_size();
    assert!(size.x > 0 && size.y > 0);
}

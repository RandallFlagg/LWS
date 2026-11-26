//! Unit tests for lws-ui menus (mirrors C++ menu tests).

#![allow(warnings)]

use lws_core::event::EventResponse;
use lws_ui::menu::{ContextMenu, MenuBar, MenuItem};
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn menu_item_defaults() {
    let item = MenuItem::new(1, "File");
    assert_eq!(item.id, 1);
    assert_eq!(item.text, "File");
    assert!(item.enabled);
    assert!(!item.checked);
    assert!(!item.separator);
    assert!(item.submenu.is_none());
    assert!(item.on_click.is_none());
}

#[test]
fn menu_item_separator() {
    let item = MenuItem::separator();
    assert!(!item.enabled);
    assert!(item.separator);
    assert_eq!(item.text, "");
}

#[test]
fn menu_item_on_click_can_be_set() {
    let mut item = MenuItem::new(1, "File");
    item.on_click(move |_| {});
    assert_eq!(item.id, 1);
    assert_eq!(item.text, "File");
}

#[test]
fn context_menu_add_and_show() {
    let mut menu = ContextMenu::new();
    menu.add_item(MenuItem::new(1, "Open"));
    menu.add_item(MenuItem::new(2, "Save"));
    assert_eq!(menu.items.len(), 2);
    menu.show(10, 20);
    assert!(menu.visible);
    assert_eq!(menu.position.x, 10);
    assert_eq!(menu.position.y, 20);
}

#[test]
fn context_menu_hide() {
    let mut menu = ContextMenu::new();
    menu.show(0, 0);
    assert!(menu.visible);
    menu.hide();
    assert!(!menu.visible);
}

#[test]
fn context_menu_click_item_invokes_handler() {
    let mut menu = ContextMenu::new();
    let clicked_id = Rc::new(Cell::new(None as Option<u64>));
    let clicked_c = Rc::clone(&clicked_id);
    menu.add_item({
        let mut item = MenuItem::new(1, "Open");
        item.on_click(move |id| {
            clicked_c.set(Some(id));
        });
        item
    });
    menu.show(0, 0);
    assert_eq!(menu.click_item(1), EventResponse::Handled);
    assert_eq!(clicked_id.get(), Some(1));
    assert!(!menu.visible);
}

#[test]
fn context_menu_click_unknown_item() {
    let mut menu = ContextMenu::new();
    menu.add_item(MenuItem::new(1, "Open"));
    menu.show(0, 0);
    assert_eq!(menu.click_item(99), EventResponse::Unhandled);
    assert!(menu.visible);
}

#[test]
fn context_menu_click_disabled_item() {
    let mut menu = ContextMenu::new();
    let mut item = MenuItem::new(1, "Open");
    item.enabled = false;
    menu.add_item(item);
    menu.show(0, 0);
    assert_eq!(menu.click_item(1), EventResponse::Unhandled);
    assert!(menu.visible);
}

#[test]
fn context_menu_submenu_click() {
    let mut menu = ContextMenu::new();
    let clicked_id = Rc::new(Cell::new(None as Option<u64>));
    let clicked_c = Rc::clone(&clicked_id);
    let mut parent = MenuItem::new(10, "Parent");
    let mut child = MenuItem::new(20, "Child");
    child.on_click(move |id| {
        clicked_c.set(Some(id));
    });
    parent.submenu = Some(vec![child]);
    menu.add_item(parent);
    assert_eq!(menu.click_item(20), EventResponse::Handled);
    assert_eq!(clicked_id.get(), Some(20));
    assert!(!menu.visible);
}

#[test]
fn menu_bar_add_menu() {
    let mut bar = MenuBar::new();
    let items = bar.add_menu("File");
    items.push(MenuItem::new(1, "Open"));
    items.push(MenuItem::new(2, "Save"));
    assert_eq!(bar.menus.len(), 1);
    assert_eq!(bar.menus[0].0, "File");
    assert_eq!(bar.menus[0].1.len(), 2);
}

#[test]
fn menu_bar_show_hide() {
    let mut bar = MenuBar::new();
    bar.add_menu("File");
    bar.show();
    assert!(bar.visible);
    bar.hide();
    assert!(!bar.visible);
}

#[test]
fn menu_bar_default_constructor() {
    let bar = MenuBar::new();
    assert!(bar.menus.is_empty());
    assert!(!bar.visible);
}

#[test]
fn context_menu_default_constructor() {
    let menu = ContextMenu::new();
    assert!(menu.items.is_empty());
    assert_eq!(menu.position.x, 0);
    assert_eq!(menu.position.y, 0);
    assert!(!menu.visible);
}

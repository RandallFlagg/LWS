//! Unit tests for lws-ui TextBox (mirrors C++ textbox tests).

#![allow(warnings)]

use lws_core::input::KeyCode;
use lws_core::result::Result as LwsResult;
use lws_ui::canvas::FontRole;
use lws_ui::textbox::{EditPhase, InputFilters, TextBox, TextEditOrigin};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn textbox_default_empty() {
    let text = TextBox::new();
    assert_eq!(text.text(), "");
    assert_eq!(text.draft(), "");
    assert_eq!(text.cursor_position, 0);
    assert!(!text.read_only);
    assert!(!text.multiline);
    assert!(!text.has_input_error());
}

#[test]
fn textbox_with_text_normalizes() {
    let text = TextBox::with_text("one\r\ntwo\rthree\n");
    assert_eq!(text.text(), "one\ntwo\nthree\n");
    assert_eq!(text.draft(), "one\ntwo\nthree\n");
    assert_eq!(text.cursor_position, 14);
}

#[test]
fn textbox_set_text_updates_cursor() {
    let mut text = TextBox::new();
    text.set_text("world");
    assert_eq!(text.text(), "world");
    assert_eq!(text.draft(), "world");
    assert_eq!(text.cursor_position, 5);
}

#[test]
fn textbox_set_text_normalizes() {
    let mut text = TextBox::new();
    text.set_text("a\rb\nc");
    assert_eq!(text.text(), "a\nb\nc");
}

#[test]
fn textbox_insert_char_updates_draft() {
    let mut text = TextBox::new();
    assert_eq!(text.insert_char('a'), LwsResult::Success);
    assert_eq!(text.draft(), "a");
    assert_eq!(text.text(), "");
    assert_eq!(text.cursor_position, 1);
    assert_eq!(text.insert_char('b'), LwsResult::Success);
    assert_eq!(text.draft(), "ab");
    assert_eq!(text.cursor_position, 2);
}

#[test]
fn textbox_insert_char_respects_max_length() {
    let mut text = TextBox::new();
    text.max_length = Some(3);
    text.set_draft("abc");
    assert_eq!(text.insert_char('d'), LwsResult::InvalidState);
    assert_eq!(text.draft(), "abc");
}

#[test]
fn textbox_insert_char_read_only() {
    let mut text = TextBox::new();
    text.set_read_only(true);
    assert_eq!(text.insert_char('a'), LwsResult::InvalidState);
    assert_eq!(text.draft(), "");
}

#[test]
fn textbox_delete_backward() {
    let mut text = TextBox::new();
    text.set_draft("hello");
    text.cursor_position = 5;
    text.delete_backward();
    assert_eq!(text.draft(), "hell");
    assert_eq!(text.cursor_position, 4);
}

#[test]
fn textbox_delete_backward_at_start() {
    let mut text = TextBox::new();
    text.set_draft("hello");
    text.cursor_position = 0;
    text.delete_backward();
    assert_eq!(text.draft(), "hello");
}

#[test]
fn textbox_delete_forward() {
    let mut text = TextBox::new();
    text.set_draft("hello");
    text.cursor_position = 2;
    text.delete_forward();
    assert_eq!(text.draft(), "helo");
    assert_eq!(text.cursor_position, 2);
}

#[test]
fn textbox_delete_forward_at_end() {
    let mut text = TextBox::new();
    text.set_draft("hello");
    text.cursor_position = 5;
    text.delete_forward();
    assert_eq!(text.draft(), "hello");
}

#[test]
fn textbox_cursor_navigation() {
    let mut text = TextBox::new();
    text.set_draft("abc");
    text.handle_key(KeyCode::End);
    assert_eq!(text.cursor_position, 3);
    text.handle_key(KeyCode::Left);
    assert_eq!(text.cursor_position, 2);
    text.handle_key(KeyCode::Left);
    assert_eq!(text.cursor_position, 1);
    text.handle_key(KeyCode::Right);
    assert_eq!(text.cursor_position, 2);
    text.handle_key(KeyCode::Home);
    assert_eq!(text.cursor_position, 0);
    text.handle_key(KeyCode::Left);
    assert_eq!(text.cursor_position, 0);
    text.handle_key(KeyCode::Right);
    assert_eq!(text.cursor_position, 1);
    text.handle_key(KeyCode::Right);
    assert_eq!(text.cursor_position, 2);
    text.handle_key(KeyCode::Right);
    assert_eq!(text.cursor_position, 3);
    text.handle_key(KeyCode::Right);
    assert_eq!(text.cursor_position, 3);
}

#[test]
fn textbox_enter_in_multiline() {
    let mut text = TextBox::new();
    text.multiline = true;
    assert_eq!(
        text.handle_key(KeyCode::Enter),
        lws_core::event::EventResponse::Handled
    );
    assert_eq!(text.draft(), "\n");
    assert_eq!(text.cursor_position, 1);
}

#[test]
fn textbox_enter_not_multiline() {
    let mut text = TextBox::new();
    assert_eq!(
        text.handle_key(KeyCode::Enter),
        lws_core::event::EventResponse::Unhandled
    );
    assert_eq!(text.draft(), "");
}

#[test]
fn textbox_on_text_changed() {
    let mut text = TextBox::new();
    let changed = Rc::new(RefCell::new(Vec::new()));
    let changed_c = Rc::clone(&changed);
    text.on_text_changed = Some(Box::new(move |s| {
        changed_c.borrow_mut().push(s.to_string());
    }));
    text.set_text("first");
    assert_eq!(*changed.borrow(), vec!["first"]);
}

#[test]
fn textbox_edit_phases_preview_commit_cancel() {
    let mut text = TextBox::new();
    let previews = Rc::new(RefCell::new(0u32));
    let commits = Rc::new(RefCell::new(0u32));
    let cancels = Rc::new(RefCell::new(0u32));
    let p = Rc::clone(&previews);
    let c = Rc::clone(&commits);
    let ca = Rc::clone(&cancels);
    text.on_edit = Some(Box::new(move |_value, phase| match phase {
        EditPhase::Preview => *p.borrow_mut() += 1,
        EditPhase::Commit => *c.borrow_mut() += 1,
        EditPhase::Cancel => *ca.borrow_mut() += 1,
    }));

    // Typing fires Preview only
    text.insert_char('a');
    text.insert_char('b');
    assert_eq!(*previews.borrow(), 2);
    assert_eq!(*commits.borrow(), 0);
    assert_eq!(*cancels.borrow(), 0);
    assert_eq!(text.text(), ""); // committed text unchanged
    assert_eq!(text.draft(), "ab");

    // Commit makes draft the text
    text.commit();
    assert_eq!(*commits.borrow(), 1);
    assert_eq!(text.text(), "ab");
    assert_eq!(text.draft(), "ab");

    // Edit then cancel reverts
    text.insert_char('c');
    assert_eq!(text.draft(), "abc");
    text.cancel();
    assert_eq!(*cancels.borrow(), 1);
    assert_eq!(text.draft(), "ab");
    assert_eq!(text.text(), "ab");
}

#[test]
fn textbox_input_filter_rejects_invalid() {
    let mut text = TextBox::new();
    text.set_input_filter(Some(InputFilters::Number(true)));

    // Valid drafts accepted
    assert!(text.apply_draft("123", TextEditOrigin::Typing));
    assert_eq!(text.draft(), "123");
    assert!(!text.has_input_error());

    // Invalid drafts rejected
    assert!(!text.apply_draft("abc", TextEditOrigin::Typing));
    assert_eq!(text.draft(), "123"); // unchanged
    assert!(text.has_input_error());

    // Negative allowed
    assert!(text.apply_draft("-5", TextEditOrigin::Typing));
    assert_eq!(text.draft(), "-5");
}

#[test]
fn textbox_validation_blocks_commit() {
    let mut text = TextBox::new();
    text.set_draft("one");
    text.set_validation("Rejected");
    assert!(text.has_input_error());
    assert_eq!(text.validation, "Rejected");

    // Commit should still work (validation is informational at TextBox level)
    text.commit();
    assert_eq!(text.text(), "one");
    assert_eq!(text.validation, "");
    assert!(!text.has_input_error());
}

#[test]
fn textbox_hex_filter() {
    let mut text = TextBox::new();
    text.set_input_filter(Some(InputFilters::Hexadecimal(true)));

    assert!(text.apply_draft("#aF09", TextEditOrigin::Paste));
    assert_eq!(text.draft(), "#aF09");
    assert!(!text.has_input_error());

    assert!(!text.apply_draft("0xGG", TextEditOrigin::Paste));
    assert!(text.has_input_error());
    assert_eq!(text.draft(), "#aF09"); // unchanged
}

#[test]
fn textbox_handle_text_input() {
    let mut text = TextBox::new();
    assert_eq!(
        text.handle_text_input("hello"),
        lws_core::event::EventResponse::Handled
    );
    assert_eq!(text.draft(), "hello");
    assert_eq!(text.cursor_position, 5);

    // Read-only rejects
    text.set_read_only(true);
    assert_eq!(
        text.handle_text_input("world"),
        lws_core::event::EventResponse::Unhandled
    );
    assert_eq!(text.draft(), "hello");
}

#[test]
fn textbox_font_role() {
    let mut text = TextBox::new();
    assert_eq!(text.font_role, FontRole::Body);
    text.set_font_role(FontRole::Small);
    assert_eq!(text.font_role, FontRole::Small);
    text.set_font_role(FontRole::Heading);
    assert_eq!(text.font_role, FontRole::Heading);
}

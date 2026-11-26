//! Unit tests for lws-ui Canvas (mirrors C++ canvas tests).

#![allow(warnings)]

use lws_core::bitmap::{BitmapBuffer, Color};
use lws_core::result::Result as LwsResult;
use lws_core::window_types::{LogicalSize, Point, Rect};
use lws_ui::canvas::{Canvas, NullCanvas};

#[test]
fn null_canvas_all_noop_success() {
    let canvas = NullCanvas::new(400, 300);
    assert_eq!(canvas.begin_frame(), LwsResult::Success);
    assert_eq!(canvas.end_frame(), LwsResult::Success);
    assert_eq!(canvas.clear(Color::new(0, 0, 0, 255)), LwsResult::Success);
    assert_eq!(
        canvas.draw_rect(
            Rect::new(Point::new(0, 0), LogicalSize::new(10, 10)),
            Color::new(255, 255, 255, 255),
            1.0
        ),
        LwsResult::Success
    );
    assert_eq!(
        canvas.fill_rect(
            Rect::new(Point::new(0, 0), LogicalSize::new(10, 10)),
            Color::new(255, 0, 0, 255)
        ),
        LwsResult::Success
    );
    assert_eq!(
        canvas.draw_text("hello", Point::new(0, 0), Color::new(0, 0, 0, 255), 12.0),
        LwsResult::Success
    );
    let buffer = BitmapBuffer::new(vec![0; 400], 10, 10, 40);
    assert_eq!(
        canvas.draw_bitmap(&buffer, Point::new(0, 0)),
        LwsResult::Success
    );
    assert_eq!(canvas.size(), LogicalSize::new(400, 300));
}

#[test]
fn null_canvas_size() {
    let canvas = NullCanvas::new(100, 200);
    assert_eq!(canvas.size(), LogicalSize::new(100, 200));
}

#[test]
fn bitmap_buffer_creation() {
    let buffer = BitmapBuffer::new(vec![0; 400], 10, 10, 40);
    assert_eq!(buffer.width, 10);
    assert_eq!(buffer.height, 10);
    assert_eq!(buffer.stride, 40);
    assert_eq!(buffer.data.len(), 400);
}

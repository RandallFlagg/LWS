//! Tests for font rendering via `fontdue` (mirrors C++ canvas text tests).

use lws_core::bitmap::{BitmapBuffer, Color};
use lws_core::window_types::Point;
use lws_ui::canvas::{Canvas, RasterCanvas};
use lws_ui::control::Control;
use lws_ui::radio_group::Choice;

#[test]
fn fontdue_loads_embedded_font() {
    let canvas = RasterCanvas::new(400, 300);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    assert!(
        canvas
            .draw_text(
                "Hello, World!",
                Point::new(10, 10),
                Color::new(0, 0, 0, 255),
                16.0
            )
            .is_success()
    );
    let bitmap = canvas
        .frame_bitmap()
        .expect("raster canvas produces bitmap");
    assert_eq!(bitmap.width, 400);
    assert_eq!(bitmap.height, 300);
    // Verify at least one pixel was drawn (non-white text pixel)
    let mut drawn = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 200 || pixel[1] < 200 || pixel[2] < 200 {
            drawn += 1;
        }
    }
    assert!(drawn > 0, "expected glyph pixels to be drawn");
}

#[test]
fn fontdue_draw_text_wrapped_returns_height() {
    let canvas = RasterCanvas::new(400, 300);
    let height = canvas.draw_text_wrapped(
        "This is a long line that should wrap within the available width",
        Point::new(10, 10),
        100.0,
        Color::new(0, 0, 0, 255),
        12.0,
    );
    assert!(height > 0.0, "wrapped text height should be positive");
}

#[test]
fn fontdue_measure_text_height_returns_positive() {
    let canvas = RasterCanvas::new(400, 300);
    let height = canvas.measure_text_height("Hello", 200.0, 16.0);
    assert!(height > 0.0, "measured text height should be positive");
}

#[test]
fn fontdue_newlines_advance_vertical_position() {
    let canvas = RasterCanvas::new(400, 300);
    let h1 = canvas.measure_text_height("Line one", 400.0, 16.0);
    let h2 = canvas.measure_text_height("Line one\nLine two", 400.0, 16.0);
    assert!(h2 > h1, "multi-line text should be taller than single line");
}

#[test]
fn button_paint_draws_pixels() {
    let mut button = lws_ui::control::Button::new("Click");
    button.set_rect(10, 10, 100, 30);
    let canvas = RasterCanvas::new(200, 200);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    button.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(non_white > 0, "button paint should produce visible pixels");
}

#[test]
fn checkbox_paint_draws_pixels() {
    let mut checkbox = lws_ui::checkbox::CheckBox::new("Agree");
    checkbox.set_rect(10, 10, 60, 20);
    let canvas = RasterCanvas::new(200, 200);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    checkbox.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(
        non_white > 0,
        "checkbox paint should produce visible pixels"
    );
}

#[test]
fn scrollbar_paint_draws_pixels() {
    let mut scrollbar = lws_ui::scroll_bar::ScrollBar::new();
    scrollbar.set_rect(10, 10, 16, 200);
    let canvas = RasterCanvas::new(200, 300);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    scrollbar.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(
        non_white > 0,
        "scrollbar paint should produce visible pixels"
    );
}

#[test]
fn radio_button_paint_draws_pixels() {
    let mut radio = lws_ui::radio_button::RadioButton::new("Option", "group");
    radio.set_rect(10, 10, 80, 20);
    let canvas = RasterCanvas::new(200, 200);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    radio.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(
        non_white > 0,
        "radio button paint should produce visible pixels"
    );
}

#[test]
fn image_paint_draws_pixels() {
    let mut image = lws_ui::image::Image::new();
    image.set_rect(10, 10, 32, 32);
    image.set_bitmap(BitmapBuffer::new(
        vec![
            40, 140, 230, 255, 230, 140, 40, 255, 230, 140, 40, 255, 40, 140, 230, 255,
        ],
        2,
        2,
        8,
    ));
    let canvas = RasterCanvas::new(200, 200);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    image.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(non_white > 0, "image paint should produce visible pixels");
}

#[test]
fn glyph_button_paint_draws_pixels() {
    let mut btn = lws_ui::glyph_button::GlyphButton::new(lws_ui::glyph_button::Glyph::ChevronDown);
    btn.set_rect(10, 10, 24, 24);
    let canvas = RasterCanvas::new(200, 200);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    btn.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(
        non_white > 0,
        "glyph button paint should produce visible pixels"
    );
}

#[test]
fn radio_group_paint_draws_pixels() {
    let mut group = lws_ui::radio_group::RadioGroup::new();
    group.add_item(Choice::new("Option A", "Option A"));
    group.add_item(Choice::new("Option B", "Option B"));
    group.set_rect(10, 10, 100, 60);
    let canvas = RasterCanvas::new(200, 200);
    assert!(canvas.begin_frame().is_success());
    assert!(canvas.clear(Color::new(255, 255, 255, 255)).is_success());
    group.paint(&canvas);
    let bitmap = canvas.frame_bitmap().expect("bitmap");
    let mut non_white = 0u32;
    for pixel in bitmap.data.chunks_exact(4) {
        if pixel[0] < 250 || pixel[1] < 250 || pixel[2] < 250 {
            non_white += 1;
        }
    }
    assert!(
        non_white > 0,
        "radio group paint should produce visible pixels"
    );
}

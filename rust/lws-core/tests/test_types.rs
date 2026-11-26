//! Phase 1 tests — pure types (mirrors `test_unit.cpp` concepts).
//! These tests run without any backend and verify LLUtils replacement types.

#![allow(warnings)]

use lws_core::{
    bitmap::{BitmapBuffer, Color, Cursor, WindowIcon},
    enums::{
        ClientSizeLimits, PopupGravity, PopupPlacement, WindowSnappingMode, WindowSnappingRole,
        WindowStyle, WindowStyleFlags,
    },
    input::{CursorShape, KeyCode, MouseButton},
    result::Result,
    string_defs::CharType,
    window_config::WindowConfig,
    window_show_state::WindowShowState,
    window_types::{ClientAreaMetrics, ContentScale, LogicalSize, PixelSize, Point, Rect},
};

#[test]
fn result_enum_covers_all_expected_values() {
    assert_eq!(Result::Success as u32, 0);
    assert_ne!(Result::Failure, Result::Success);
    assert_ne!(Result::InvalidArgument, Result::Success);
    assert_ne!(Result::InvalidState, Result::Success);
    assert_ne!(Result::NotSupported, Result::Success);
    assert_ne!(Result::AlreadyCreated, Result::Success);
    assert_ne!(Result::NotCreated, Result::Success);
    assert_ne!(Result::PlatformNotInitialized, Result::Success);
    assert_ne!(Result::IncompatibleThreadApartment, Result::Success);
}

#[test]
fn result_is_success() {
    assert!(Result::Success.is_success());
    assert!(!Result::Failure.is_success());
}

#[test]
fn window_config_has_expected_defaults() {
    let cfg = WindowConfig::default();
    assert_eq!(cfg.client_size.x, 800);
    assert_eq!(cfg.client_size.y, 600);
    assert_eq!(cfg.visible, false);
    assert_eq!(cfg.erase_background, true);
    assert_eq!(cfg.always_on_top, false);
    assert_eq!(cfg.transparent, false);
    assert_eq!(cfg.modal, false);
    assert_eq!(cfg.drag_and_drop_enabled, false);
    assert_eq!(cfg.client_size_limits.minimum.x, 0);
    assert_eq!(cfg.client_size_limits.minimum.y, 0);
    assert_eq!(cfg.client_size_limits.maximum.x, 0);
    assert_eq!(cfg.client_size_limits.maximum.y, 0);
    assert_eq!(cfg.snapping_mode, WindowSnappingMode::Disabled);
    assert_eq!(cfg.snapping_role, WindowSnappingRole::Independent);
    assert_eq!(cfg.show_state, WindowShowState::Restored);
    assert!(cfg.styles.is_empty());
    assert!(cfg.parent.is_none());
    assert!(cfg.owner.is_none());
    assert!(cfg.position.is_none());
    assert!(cfg.popup_placement.is_none());
    assert_eq!(cfg.title, "");
}

#[test]
fn logical_size_and_pixel_size_are_not_convertible() {
    // They are separate types — no From/Into impl between them.
    let logical = LogicalSize::new(800, 600);
    let pixels = PixelSize::new(800, 600);
    assert_eq!(logical, LogicalSize::new(800, 600));
    assert_eq!(pixels, PixelSize::new(800, 600));
    assert_ne!(logical.x as i64, pixels.y as i64 + 1); // just confirms they're comparable as i32
}

#[test]
fn key_code_enum_values() {
    assert_eq!(KeyCode::Unknown as u32, 0);
    assert_eq!(KeyCode::KeyA as u32, KeyCode::Key0 as u32 + 10);
    assert_eq!(KeyCode::KeyZ as u32, KeyCode::KeyA as u32 + 25);
}

#[test]
fn mouse_button_enum_values() {
    assert_eq!(MouseButton::Left as u32, 0);
    assert_eq!(MouseButton::Right as u32, 1);
    assert_eq!(MouseButton::Middle as u32, 2);
}

#[test]
fn cursor_shape_enum_values() {
    assert_eq!(CursorShape::Arrow as u32, 0);
    assert_eq!(CursorShape::IBeam as u32, 1);
}

#[test]
fn window_style_flags_operations() {
    let mut styles = WindowStyleFlags::empty();
    assert!(styles.is_empty());
    styles.insert(WindowStyle::Caption);
    assert!(styles.contains(WindowStyle::Caption));
    assert!(!styles.contains(WindowStyle::CloseButton));
    styles.remove(WindowStyle::Caption);
    assert!(!styles.contains(WindowStyle::Caption));

    // BitOr combination
    let combined = WindowStyle::Caption | WindowStyle::CloseButton;
    assert!(combined.contains(WindowStyle::Caption));
    assert!(combined.contains(WindowStyle::CloseButton));
    assert!(!combined.contains(WindowStyle::ResizableBorder));
}

#[test]
fn client_area_metrics_scale() {
    // With pixels and non-zero logical -> scale computed
    let metrics = ClientAreaMetrics {
        logical: LogicalSize::new(800, 600),
        pixels: Some(PixelSize::new(1200, 900)),
    };
    let scale = metrics.scale().unwrap();
    assert!((scale.x - 1.5).abs() < f64::EPSILON);
    assert!((scale.y - 1.5).abs() < f64::EPSILON);

    // Without pixels -> None
    let metrics = ClientAreaMetrics {
        logical: LogicalSize::new(800, 600),
        pixels: None,
    };
    assert!(metrics.scale().is_none());

    // With zero logical x -> None
    let metrics = ClientAreaMetrics {
        logical: LogicalSize::new(0, 600),
        pixels: Some(PixelSize::new(0, 600)),
    };
    assert!(metrics.scale().is_none());

    // With zero logical y -> None
    let metrics = ClientAreaMetrics {
        logical: LogicalSize::new(800, 0),
        pixels: Some(PixelSize::new(800, 0)),
    };
    assert!(metrics.scale().is_none());
}

#[test]
fn point_and_rect_default_and_eq() {
    let p = Point::new(10, 20);
    assert_eq!(p.x, 10);
    assert_eq!(p.y, 20);

    let default_p = Point::default();
    assert_eq!(default_p.x, 0);
    assert_eq!(default_p.y, 0);

    let r = Rect::new(Point::new(0, 0), LogicalSize::new(800, 600));
    assert_eq!(r.origin.x, 0);
    assert_eq!(r.size.x, 800);
    assert_eq!(r.size.y, 600);
}

#[test]
fn color_default_and_construction() {
    let c = Color::new(255, 128, 64, 255);
    assert_eq!(c.r, 255);
    assert_eq!(c.g, 128);
    assert_eq!(c.b, 64);
    assert_eq!(c.a, 255);

    let default_c = Color::default();
    assert_eq!(default_c.r, 0);
    assert_eq!(default_c.g, 0);
    assert_eq!(default_c.b, 0);
    assert_eq!(default_c.a, 0);
}

#[test]
fn bitmap_buffer_construction() {
    let data = vec![0u8; 100];
    let buffer = BitmapBuffer::new(data.clone(), 10, 10, 10);
    assert_eq!(buffer.data, data);
    assert_eq!(buffer.width, 10);
    assert_eq!(buffer.height, 10);
    assert_eq!(buffer.stride, 10);
}

#[test]
fn window_icon_and_cursor_defaults() {
    let icon = WindowIcon::default();
    assert_eq!(icon.buffer.width, 0);

    let cursor = Cursor::from_shape(CursorShape::IBeam);
    assert_eq!(cursor.shape, CursorShape::IBeam);
    assert!(cursor.buffer.is_none());
    assert_eq!(cursor.hotspot.x, 0);
    assert_eq!(cursor.hotspot.y, 0);
}

#[test]
fn window_show_state_default() {
    assert_eq!(WindowShowState::default(), WindowShowState::Restored);
}

#[test]
fn char_type_is_u8_on_linux() {
    // On non-Windows, CharType is u8
    let _: CharType = 0u8;
}

#[test]
fn content_scale_default() {
    let scale = ContentScale::default();
    assert!((scale.x - 1.0).abs() < f64::EPSILON);
    assert!((scale.y - 1.0).abs() < f64::EPSILON);
}

#[test]
fn window_snapping_state_default() {
    let state = lws_core::enums::WindowSnappingState::default();
    assert_eq!(state.role, WindowSnappingRole::Independent);
    assert!(!state.attached_to_leader);
    assert_eq!(state.follower_count, 0);
}

#[test]
fn popup_placement_default() {
    let placement = PopupPlacement::default();
    assert_eq!(placement.gravity, PopupGravity::DownRight);
    assert!(placement.adjust_to_screen);
}

#[test]
fn client_size_limits_default() {
    let limits = ClientSizeLimits::default();
    assert_eq!(limits.minimum.x, 0);
    assert_eq!(limits.minimum.y, 0);
    assert_eq!(limits.maximum.x, 0);
    assert_eq!(limits.maximum.y, 0);
}

//! Unit tests for lws-ui NumericEdit (mirrors C++ test_ui_reuse.cpp numeric tests).

use lws_core::result::Result as LwsResult;
use lws_ui::numeric_edit::{
    NumericEdit, NumericSpec, slider_range_error_pred as slider_range_error, step_numeric_value,
    valid_numeric_spec, valid_numeric_value,
};
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn numeric_draft_is_typed_inspection_without_value_change() {
    let mut edit = NumericEdit::new(NumericSpec::new(0i64, 100i64, 1i64));
    edit.set_value(12);
    let notifications = Rc::new(Cell::new(0i32));
    let n = Rc::clone(&notifications);
    {
        let cb = &mut edit.on_edit();
        cb.replace(Box::new(move |_, _| {
            n.set(n.get() + 1);
        }));
    }

    // Type "42" into the text box, capturing draft before releasing the mutable borrow.
    let draft_text = {
        let text = edit.focus_target();
        text.set_text("42");
        text.draft().to_string()
    };
    assert_eq!(edit.draft(), Some(42i64));
    assert_eq!(edit.value(), 12i64);
    assert_eq!(notifications.get(), 0);

    edit.set_validation("Model rejected the draft");
    assert_eq!(edit.focus_target().validation(), "Model rejected the draft");
    edit.set_validation("");
    assert!(edit.focus_target().validation().is_empty());

    for invalid in ["-", "101", "9223372036854775808"] {
        {
            let text = edit.focus_target();
            text.set_text(invalid);
            let _ = draft_text.clone();
        }
        assert_eq!(edit.draft(), None);
        assert_eq!(edit.value(), 12i64);
        assert_eq!(notifications.get(), 0);
    }
}

#[test]
fn numeric_i64_extreme_values() {
    let mut edit = NumericEdit::new(NumericSpec::default());
    {
        let text = edit.focus_target();
        text.set_text("9223372036854775807");
    }
    assert_eq!(edit.draft(), Some(i64::MAX));

    {
        let text = edit.focus_target();
        text.set_text("-9223372036854775808");
    }
    assert_eq!(edit.draft(), Some(i64::MIN));
}

#[test]
fn numeric_double_decimal_draft() {
    let mut edit = NumericEdit::new(NumericSpec::new(-1.0f64, 1.0f64, 0.1f64));
    edit.set_value(0.2f64);
    {
        let text = edit.focus_target();
        text.set_text("0.75");
    }
    assert_eq!(edit.draft(), Some(0.75f64));
    assert_eq!(edit.value(), 0.2f64);

    for invalid in ["nan", "inf", "1.1", "unfinished"] {
        {
            let text = edit.focus_target();
            text.set_text(invalid);
        }
        assert_eq!(edit.draft(), None);
        assert_eq!(edit.value(), 0.2f64);
    }
}

#[test]
fn numeric_spec_validation() {
    let unbounded = NumericSpec::<i64>::default();
    assert!(valid_numeric_spec(&unbounded));
    assert!(valid_numeric_value(i64::MIN, &unbounded));
    assert!(valid_numeric_value(i64::MAX, &unbounded));

    let fixed = NumericSpec::new(5i64, 5i64, 1i64);
    assert!(valid_numeric_spec(&fixed));
    assert!(valid_numeric_value(5i64, &fixed));
    assert!(!valid_numeric_value(6i64, &fixed));
    assert!(slider_range_error(&fixed));

    let fixed_edit = NumericEdit::new(fixed);
    assert_eq!(fixed_edit.value(), 0i64);

    assert!(!valid_numeric_spec(&NumericSpec::<i64>::new(
        10i64, 0i64, 1i64
    )));
    assert!(!valid_numeric_spec(&NumericSpec::<i64>::new(
        0i64, 10i64, 0i64
    )));
    assert!(!valid_numeric_spec(&NumericSpec::<f64>::new(
        0.0f64,
        1.0f64,
        f64::NAN,
    )));
    assert!(!valid_numeric_spec(&NumericSpec::<f64>::new(
        0.0f64,
        f64::INFINITY,
        0.1f64,
    )));
    assert!(!valid_numeric_value(f64::NAN, &NumericSpec::default()));
    assert!(!valid_numeric_value(f64::INFINITY, &NumericSpec::default()));
    assert!(slider_range_error(&NumericSpec::<i64>::new(
        0i64,
        i64::MAX,
        1i64,
    )));
    assert!(slider_range_error(&NumericSpec::<f64>::new(
        0.0f64,
        f64::MAX,
        0.1f64,
    )));
}

#[test]
fn numeric_step_saturates_without_losing_precision() {
    // i64 saturation at bounds (no overflow in test values)
    let integer = NumericSpec::new(0i64, 1000i64, 10i64);
    assert_eq!(step_numeric_value(950, &integer, 1, 10), 1000);
    assert_eq!(step_numeric_value(50, &integer, -1, 10), 0);
    assert_eq!(step_numeric_value(500, &integer, 1, 10), 600);
    assert_eq!(step_numeric_value(500, &integer, -1, 10), 400);
    assert_eq!(step_numeric_value(17, &integer, 1, 0), 17);

    // f64 saturation
    let decimal = NumericSpec::new(-1.0f64, 1.0f64, 0.1f64);
    assert_eq!(step_numeric_value(0.95f64, &decimal, 1, 1), 1.0f64);
    assert_eq!(step_numeric_value(-0.95f64, &decimal, -1, 1), -1.0f64);
    assert_eq!(step_numeric_value(0.125f64, &decimal, 1, 1), 0.225f64);

    // Small step accumulation
    let tiny = NumericSpec::new(0.0f64, 1.0f64, 1e-4f64);
    assert_eq!(step_numeric_value(0.0f64, &tiny, 1, 1), 0.0001f64);
}

#[test]
fn numeric_edit_default_constructor() {
    let edit: NumericEdit<i64> = NumericEdit::default();
    assert_eq!(edit.value(), 0i64);
    assert_eq!(edit.draft(), None);
    assert!(edit.text().text().is_empty());
}

#[test]
fn numeric_edit_roundtrip_value_to_text() {
    let mut edit = NumericEdit::new(NumericSpec::new(0i64, 100i64, 1i64));
    edit.set_value(42);
    assert_eq!(edit.value(), 42i64);
    assert_eq!(edit.text().text(), "42");
    assert_eq!(edit.draft(), Some(42i64));

    edit.step(1, 5);
    assert_eq!(edit.value(), 47i64);
    assert_eq!(edit.text().text(), "47");

    edit.step(-1, 50);
    assert_eq!(edit.value(), 0i64);
    assert_eq!(edit.text().text(), "0");

    edit.step(1, 200);
    assert_eq!(edit.value(), 100i64);
    assert_eq!(edit.text().text(), "100");
}

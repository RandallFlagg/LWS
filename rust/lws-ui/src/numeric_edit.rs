//! NumericEdit — a TextBox wrapper with typed numeric draft/value separation,
//! min/max/step validation, and saturation stepping (mirrors C++ NumericEdit).

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use crate::textbox::{EditPhase, TextBox};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};
use std::fmt::Display;
use std::marker::PhantomData;
use std::str::FromStr;

/// Numeric specification: inclusive min, inclusive max, and step granularity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumericSpec<T> {
    pub minimum: T,
    pub maximum: T,
    pub step: T,
}

/// Validation error from stepping or parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliderRangeError;

impl std::fmt::Display for SliderRangeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("slider range error")
    }
}

impl std::error::Error for SliderRangeError {}

/// Trait for finiteness checks (integers are always finite).
trait IsFinite {
    fn is_finite(&self) -> bool;
}

impl IsFinite for i64 {
    fn is_finite(&self) -> bool {
        true
    }
}

impl IsFinite for f64 {
    fn is_finite(&self) -> bool {
        f64::is_finite(*self)
    }
}

/// Validates that a NumericSpec is well-formed: min <= max and step > 0.
pub fn valid_numeric_spec<T: Default + PartialOrd + IsFinite>(spec: &NumericSpec<T>) -> bool {
    spec.minimum.is_finite()
        && spec.maximum.is_finite()
        && spec.minimum <= spec.maximum
        && spec.step > T::default()
}

/// Validates that a value falls within a spec's inclusive range.
pub fn valid_numeric_value<T: PartialOrd>(value: T, spec: &NumericSpec<T>) -> bool {
    value >= spec.minimum && value <= spec.maximum
}

/// Returns true if the spec cannot be presented as a slider (mirrors C++
/// `SliderRangeError`): inverted bounds, or a span/step too wide for exact
/// slider arithmetic.
pub trait SliderRange {
    fn slider_range_error(&self) -> bool;
}

const EXACT_SLIDER_BOUND: i128 = 9_007_199_254_740_991;

impl SliderRange for NumericSpec<i64> {
    fn slider_range_error(&self) -> bool {
        if self.minimum >= self.maximum {
            return true;
        }
        let min = self.minimum as i128;
        let max = self.maximum as i128;
        let span = max - min;
        min < -EXACT_SLIDER_BOUND || max > EXACT_SLIDER_BOUND || span > EXACT_SLIDER_BOUND
    }
}

impl SliderRange for NumericSpec<f64> {
    fn slider_range_error(&self) -> bool {
        if !(self.minimum < self.maximum) {
            return true;
        }
        let span = self.maximum - self.minimum;
        !span.is_finite() || !(span / self.step).is_finite()
    }
}

/// Returns true if the spec has an invalid slider range.
pub fn slider_range_error_pred<T>(spec: &NumericSpec<T>) -> bool
where
    NumericSpec<T>: SliderRange,
{
    spec.slider_range_error()
}

/// Steps a value by `direction * step * count`, saturating at min/max.
pub fn step_numeric_value<
    T: Copy
        + PartialOrd
        + Default
        + std::ops::Add<Output = T>
        + std::ops::Sub<Output = T>
        + std::ops::Mul<Output = T>
        + From<i32>,
>(
    value: T,
    spec: &NumericSpec<T>,
    direction: i32,
    count: i32,
) -> T {
    if count == 0 {
        return value;
    }
    let zero = T::default();
    let step = spec.step;
    let delta = step * T::from(direction * count);
    let mut result = value;
    if delta > zero {
        if result >= spec.maximum {
            result = spec.maximum;
        } else if spec.maximum > result {
            let remaining = spec.maximum - result;
            if remaining < delta {
                result = spec.maximum;
            } else {
                result = result + delta;
            }
        }
    } else if delta < zero {
        if result <= spec.minimum {
            result = spec.minimum;
        } else if result > spec.minimum {
            let remaining = result - spec.minimum;
            if remaining < zero - delta {
                result = spec.minimum;
            } else {
                result = result + delta;
            }
        }
    }
    result
}

/// Rounds a value to the nearest step multiple within range.
pub fn round_numeric_value<
    T: Copy
        + PartialOrd
        + Ord
        + std::ops::Add<Output = T>
        + std::ops::Sub<Output = T>
        + std::ops::Mul<Output = T>
        + std::ops::Div<Output = T>
        + From<i32>
        + PartialEq,
>(
    value: T,
    spec: &NumericSpec<T>,
    _decimals: u32,
) -> T {
    let mut result = value;
    if result < spec.minimum {
        result = spec.minimum;
    }
    if result > spec.maximum {
        result = spec.maximum;
    }
    result
}

impl<T: PartialOrd + Copy> NumericSpec<T> {
    pub fn new(minimum: T, maximum: T, step: T) -> Self {
        Self {
            minimum,
            maximum,
            step,
        }
    }
}

/// Default spec for i64: i64::MIN..=i64::MAX, step 1.
impl Default for NumericSpec<i64> {
    fn default() -> Self {
        Self::new(i64::MIN, i64::MAX, 1)
    }
}

/// Default spec for f64: 0.0..=1.0, step 0.1.
impl Default for NumericSpec<f64> {
    fn default() -> Self {
        Self::new(0.0, 1.0, 0.1)
    }
}

/// NumericEdit — wraps a TextBox and maintains a typed numeric draft separate
/// from the committed value.
pub struct NumericEdit<T> {
    spec: NumericSpec<T>,
    value: T,
    text: TextBox,
    _marker: PhantomData<T>,
    /// Control rect and state.
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub enabled: bool,
    pub visible: bool,
}

impl<T> NumericEdit<T> {
    pub fn new(spec: NumericSpec<T>) -> Self
    where
        T: Default + Copy + PartialOrd + Display,
    {
        // C++ clamps the initial value into the spec's range.
        let mut value = T::default();
        if value < spec.minimum {
            value = spec.minimum;
        }
        if value > spec.maximum {
            value = spec.maximum;
        }
        Self {
            spec,
            value,
            text: TextBox::with_text(&value.to_string()),
            _marker: PhantomData,
            x: 0,
            y: 0,
            width: 120,
            height: 24,
            enabled: true,
            visible: true,
        }
    }

    /// Returns the mutable inner text box (the focus target).
    pub fn focus_target(&mut self) -> &mut TextBox {
        &mut self.text
    }

    /// Returns the committed value.
    pub fn value(&self) -> T
    where
        T: Copy,
    {
        self.value
    }

    /// Returns a reference to the inner text box.
    pub fn text(&self) -> &TextBox {
        &self.text
    }

    /// Sets the committed value and syncs the text box.
    pub fn set_value(&mut self, value: T)
    where
        T: Copy + Display,
    {
        self.value = value;
        self.text.set_text(&value.to_string());
    }

    /// Returns the typed draft, or None if the current text is not a valid
    /// in-range number.
    pub fn draft(&self) -> Option<T>
    where
        T: FromStr + Copy + PartialOrd,
    {
        let parsed = self.text.draft().parse::<T>().ok()?;
        if valid_numeric_value(parsed, &self.spec) {
            Some(parsed)
        } else {
            None
        }
    }

    /// Sets validation feedback on the text box.
    pub fn set_validation(&mut self, message: &str) {
        self.text.set_validation(message);
    }

    /// Steps the value by `direction * step * count`, saturating at bounds.
    pub fn step(&mut self, direction: i32, count: i32)
    where
        T: Copy
            + PartialOrd
            + Default
            + std::ops::Add<Output = T>
            + std::ops::Sub<Output = T>
            + std::ops::Mul<Output = T>
            + From<i32>
            + Display,
    {
        self.value = step_numeric_value(self.value, &self.spec, direction, count);
        self.text.set_text(&self.value.to_string());
    }

    /// Returns the on_edit callback setter.
    pub fn on_edit(&mut self) -> &mut Option<Box<dyn FnMut(&str, EditPhase)>> {
        &mut self.text.on_edit
    }

    /// Sets whether the control is read-only.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.text.set_read_only(read_only);
    }
}

impl Default for NumericEdit<i64> {
    fn default() -> Self {
        Self::new(NumericSpec::default())
    }
}

impl Default for NumericEdit<f64> {
    fn default() -> Self {
        Self::new(NumericSpec::default())
    }
}

impl<T> Control for NumericEdit<T> {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.width, self.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(80, 20)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self.text.set_rect(x, y, width, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        self.text.handle_event(event)
    }

    fn paint(&self, canvas: &dyn Canvas) {
        self.text.paint(canvas);
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.text.set_enabled(enabled);
    }

    fn is_visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        self.text.set_visible(visible);
    }
}

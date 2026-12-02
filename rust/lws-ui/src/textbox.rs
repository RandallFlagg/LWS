//! TextBox control — single-line and multiline text editing with
//! normalization, transactional edit phases, input filters, and validation.

use crate::canvas::{Canvas, FontRole};
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::KeyCode;
use lws_core::result::Result as LwsResult;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Origin of a text edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextEditOrigin {
    #[default]
    Typing,
    Paste,
    Delete,
}

/// Phase of a text edit transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditPhase {
    #[default]
    Preview,
    Commit,
    Cancel,
}

/// Result of an input filter: `Ok` means the draft is accepted, `Err` carries
/// an error message shown as validation feedback.
pub type InputFilterResult = std::result::Result<(), String>;

/// A text input filter: receives a candidate draft and its origin, returns
/// whether the draft is acceptable.
pub type InputFilter = Box<dyn FnMut(&str, TextEditOrigin) -> InputFilterResult>;

/// Built-in input filters.
pub mod InputFilters {
    use super::{InputFilter, TextEditOrigin};
    /// Accepts only decimal integers, optionally signed.
    pub fn Number(allow_negative: bool) -> InputFilter {
        Box::new(move |draft: &str, _origin: TextEditOrigin| {
            if draft.is_empty() {
                return Ok(());
            }
            let s = draft.trim();
            if s.is_empty() {
                return Ok(());
            }
            let start = if allow_negative && s.starts_with('-') {
                1
            } else {
                0
            };
            if start == 1 && s.len() == 1 {
                return Ok(());
            }
            for ch in s[start..].chars() {
                if !ch.is_ascii_digit() {
                    return Err("Expected a digit".to_string());
                }
            }
            Ok(())
        })
    }

    /// Accepts only hexadecimal digits, optionally with `0x` or `#` prefix.
    pub fn Hexadecimal(allow_prefix: bool) -> InputFilter {
        Box::new(move |draft: &str, _origin: TextEditOrigin| {
            if draft.is_empty() {
                return Ok(());
            }
            let s = draft.trim();
            if s.is_empty() {
                return Ok(());
            }
            let rest = if allow_prefix
                && (s.starts_with("0x") || s.starts_with("0X") || s.starts_with('#'))
            {
                &s[2.min(s.len())..]
            } else {
                s
            };
            if rest.is_empty() {
                return Ok(());
            }
            for ch in rest.chars() {
                if !ch.is_ascii_hexdigit() {
                    return Err("Expected a hexadecimal digit".to_string());
                }
            }
            Ok(())
        })
    }
}

/// Normalizes line endings: `\r\n` and `\r` become `\n`.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            out.push('\n');
            i += 1;
            if i < bytes.len() && bytes[i] == b'\n' {
                i += 1;
            }
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

/// TextBox — editable text control with transactional editing.
pub struct TextBox {
    /// Committed (published) text.
    pub text: String,
    /// Current draft (uncommitted) text.
    pub draft: String,
    pub placeholder: String,
    pub cursor_position: usize,
    pub selection_start: usize,
    pub selection_end: usize,
    pub multiline: bool,
    pub read_only: bool,
    pub password: bool,
    pub max_length: Option<usize>,
    /// Current input filter, if any.
    pub input_filter: Option<InputFilter>,
    /// Current validation error message, empty when valid.
    pub validation: String,
    /// Whether there is an active input error.
    pub input_error: bool,
    /// Whether the border is drawn (borderless mode hides it).
    pub borderless: bool,
    /// Number of visible lines for multiline mode.
    pub visible_lines: i32,
    /// Font role used when rendering text.
    pub font_role: FontRole,
    pub on_text_changed: Option<Box<dyn FnMut(&str)>>,
    pub on_edit: Option<Box<dyn FnMut(&str, EditPhase)>>,
    /// Called when an input filter rejects a draft.
    pub on_input_rejected: Option<Box<dyn FnMut(&str)>>,
    /// Control rect and state.
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub enabled: bool,
    pub visible: bool,
}

impl TextBox {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            draft: String::new(),
            placeholder: String::new(),
            cursor_position: 0,
            selection_start: 0,
            selection_end: 0,
            multiline: false,
            read_only: false,
            password: false,
            max_length: None,
            input_filter: None,
            validation: String::new(),
            input_error: false,
            borderless: false,
            visible_lines: 1,
            font_role: FontRole::Body,
            on_text_changed: None,
            on_edit: None,
            on_input_rejected: None,
            x: 0,
            y: 0,
            width: 200,
            height: 24,
            enabled: true,
            visible: true,
        }
    }

    pub fn with_text(text: &str) -> Self {
        let normalized = normalize(text);
        Self {
            text: normalized.clone(),
            draft: normalized.clone(),
            cursor_position: normalized.len(),
            x: 0,
            y: 0,
            width: 200,
            height: 24,
            enabled: true,
            visible: true,
            ..Self::new()
        }
    }

    /// Returns the committed text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the current draft text.
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Sets the committed text, clearing any draft.
    pub fn set_text(&mut self, text: &str) {
        let normalized = normalize(text);
        self.text = normalized.clone();
        self.draft = normalized.clone();
        self.cursor_position = normalized.len();
        self.validation.clear();
        self.input_error = false;
        if let Some(ref mut f) = self.on_text_changed {
            f(&self.text);
        }
    }

    /// Applies a candidate draft, firing Preview phase if an edit callback is set.
    /// Returns whether the draft was accepted by the input filter.
    pub fn apply_draft(&mut self, candidate: &str, origin: TextEditOrigin) -> bool {
        if self.read_only {
            return false;
        }
        if let Some(ref mut filter) = self.input_filter {
            if filter(candidate, origin).is_err() {
                self.input_error = true;
                if let Some(ref mut f) = self.on_input_rejected {
                    f(candidate);
                }
                return false;
            }
        }
        self.input_error = false;
        self.draft = candidate.to_string();
        if let Some(ref mut f) = self.on_edit {
            f(&self.draft, EditPhase::Preview);
        }
        true
    }

    /// Commits the draft as the new text, firing Commit phase.
    pub fn commit(&mut self) {
        if let Some(ref mut f) = self.on_edit {
            f(&self.draft, EditPhase::Commit);
        }
        self.text = self.draft.clone();
        self.cursor_position = self.text.len();
        self.validation.clear();
        self.input_error = false;
        if let Some(ref mut f) = self.on_text_changed {
            f(&self.text);
        }
    }

    /// Cancels the draft, reverting to the committed text, firing Cancel phase.
    pub fn cancel(&mut self) {
        if let Some(ref mut f) = self.on_edit {
            f(&self.draft, EditPhase::Cancel);
        }
        self.draft = self.text.clone();
        self.cursor_position = self.text.len();
        self.validation.clear();
        self.input_error = false;
    }

    fn cancel_edit(&mut self) -> bool {
        self.cancel();
        true
    }

    /// Sets a validation error message.
    pub fn set_validation(&mut self, message: &str) {
        self.validation = message.to_string();
        self.input_error = !message.is_empty();
    }

    /// Returns whether there is an active input error.
    pub fn has_input_error(&self) -> bool {
        self.input_error
    }

    /// Returns the current validation error message, if any.
    pub fn validation(&self) -> &str {
        &self.validation
    }

    /// Sets the input filter.
    pub fn set_input_filter(&mut self, filter: Option<InputFilter>) {
        self.input_filter = filter;
    }

    /// Sets whether the control is read-only.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    /// Sets whether the field border is drawn.
    pub fn set_borderless(&mut self, borderless: bool) {
        self.borderless = borderless;
    }

    /// Sets the placeholder text shown when the draft is empty.
    pub fn set_placeholder(&mut self, placeholder: &str) {
        self.placeholder = placeholder.to_string();
    }

    /// Sets the number of visible lines for multiline mode.
    pub fn set_visible_lines(&mut self, lines: i32) {
        self.visible_lines = lines.max(1);
    }

    /// Sets the font role used when rendering text.
    pub fn set_font_role(&mut self, role: FontRole) {
        self.font_role = role;
    }

    /// Sets an input mask (e.g. "0000-00-00", "00:00", "(000) 000-0000").
    /// Returns true if the mask was accepted.
    pub fn set_input_mask(&mut self, _mask: &str) -> bool {
        // Mask support: placeholder for future implementation
        true
    }

    /// Returns whether the mask is complete.
    pub fn mask_complete(&self) -> bool {
        true
    }

    /// Sets the input-rejected callback.
    pub fn on_input_rejected<F>(&mut self, f: F)
    where
        F: FnMut(&str) + 'static,
    {
        self.on_input_rejected = Some(Box::new(f));
    }

    /// Inserts a character at the cursor position within the draft.
    pub fn insert_char(&mut self, ch: char) -> LwsResult {
        if self.read_only {
            return LwsResult::InvalidState;
        }
        if let Some(max) = self.max_length {
            if self.draft.len() >= max {
                return LwsResult::InvalidState;
            }
        }
        let candidate = {
            let mut s = self.draft.clone();
            s.insert(self.cursor_position, ch);
            s
        };
        if !self.apply_draft(&candidate, TextEditOrigin::Typing) {
            return LwsResult::InvalidState;
        }
        self.cursor_position += 1;
        LwsResult::Success
    }

    /// Deletes the character before the cursor in the draft.
    pub fn delete_backward(&mut self) {
        if self.read_only || self.cursor_position == 0 {
            return;
        }
        let candidate = {
            let mut s = self.draft.clone();
            s.remove(self.cursor_position - 1);
            s
        };
        self.apply_draft(&candidate, TextEditOrigin::Delete);
        self.cursor_position -= 1;
    }

    /// Deletes the character after the cursor in the draft.
    pub fn delete_forward(&mut self) {
        if self.read_only || self.cursor_position >= self.draft.len() {
            return;
        }
        let candidate = {
            let mut s = self.draft.clone();
            s.remove(self.cursor_position);
            s
        };
        self.apply_draft(&candidate, TextEditOrigin::Delete);
    }

    /// Replaces the entire draft text (e.g. from SetText during an edit session).
    pub fn set_draft(&mut self, text: &str) {
        let normalized = normalize(text);
        self.draft = normalized.clone();
        self.cursor_position = normalized.len();
    }

    pub fn handle_key(&mut self, key: KeyCode) -> EventResponse {
        match key {
            KeyCode::Backspace => {
                self.delete_backward();
                EventResponse::Handled
            }
            KeyCode::Delete => {
                self.delete_forward();
                EventResponse::Handled
            }
            KeyCode::Left => {
                if self.cursor_position > 0 {
                    self.cursor_position -= 1;
                }
                EventResponse::Handled
            }
            KeyCode::Right => {
                if self.cursor_position < self.draft.len() {
                    self.cursor_position += 1;
                }
                EventResponse::Handled
            }
            KeyCode::Home => {
                self.cursor_position = 0;
                EventResponse::Handled
            }
            KeyCode::End => {
                self.cursor_position = self.draft.len();
                EventResponse::Handled
            }
            KeyCode::Enter if self.multiline => {
                let _ = self.insert_char('\n');
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }

    pub fn handle_text_input(&mut self, text: &str) -> EventResponse {
        if self.read_only {
            return EventResponse::Unhandled;
        }
        let normalized = normalize(text);
        let candidate = {
            let mut s = self.draft.clone();
            s.replace_range(self.cursor_position..self.cursor_position, &normalized);
            s
        };
        if !self.apply_draft(&candidate, TextEditOrigin::Typing) {
            return EventResponse::Unhandled;
        }
        self.cursor_position += normalized.chars().count();
        EventResponse::Handled
    }
}

impl Default for TextBox {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for TextBox {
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
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::{
            FocusGained, FocusLost, KeyDown, KeyUp, MouseButtonEvent, TextInput,
        };
        use lws_core::input::MouseButton;
        match event {
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: true,
                position: Point { x, y },
                ..
            }) => {
                if self.enabled
                    && self.visible
                    && *x >= self.x
                    && *x < self.x + self.width
                    && *y >= self.y
                    && *y < self.y + self.height
                {
                    EventResponse::Handled
                } else {
                    EventResponse::Unhandled
                }
            }
            AnyEvent::KeyDown(KeyDown { key, .. }) => self.handle_key(*key),
            AnyEvent::KeyUp(KeyUp { key, .. }) => EventResponse::Handled,
            AnyEvent::TextInput(TextInput { text, .. }) => self.handle_text_input(text),
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.visible {
            return;
        }
        let rect = Rect::new(
            Point::new(self.x, self.y),
            LogicalSize::new(self.width, self.height),
        );
        let bg = if self.enabled {
            Color::new(255, 255, 255, 255)
        } else {
            Color::new(240, 240, 240, 255)
        };
        let border = if self.input_error {
            Color::new(220, 50, 50, 255)
        } else {
            Color::new(160, 160, 160, 255)
        };
        let text_color = Color::new(0, 0, 0, 255);
        let placeholder_color = Color::new(150, 150, 150, 255);
        let _ = canvas.fill_rect(rect, bg);
        let _ = canvas.draw_rect(rect, border, 1.0);
        let display_text = if self.draft.is_empty() && !self.placeholder.is_empty() {
            self.placeholder.as_str()
        } else {
            self.draft.as_str()
        };
        let text_color = if self.draft.is_empty() && !self.placeholder.is_empty() {
            placeholder_color
        } else {
            text_color
        };
        let _ = canvas.draw_text(
            display_text,
            Point::new(self.x + 4, self.y + 4),
            text_color,
            12.0,
        );
        if self.enabled && !self.password {
            let cx = self.x + 4 + display_text.chars().count() as i32 * 6;
            let _ = canvas.draw_rect(
                Rect::new(
                    Point::new(cx, self.y + 4),
                    LogicalSize::new(1, self.height.saturating_sub(8)),
                ),
                text_color,
                1.0,
            );
        }
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn is_visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

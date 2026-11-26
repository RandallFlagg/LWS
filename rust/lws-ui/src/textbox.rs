//! TextBox control — single-line and multiline text editing.

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::KeyCode;
use lws_core::result::Result as LwsResult;

/// TextBox — editable text control.
pub struct TextBox {
    pub text: String,
    pub placeholder: String,
    pub cursor_position: usize,
    pub selection_start: usize,
    pub selection_end: usize,
    pub multiline: bool,
    pub read_only: bool,
    pub password: bool,
    pub max_length: Option<usize>,
    pub on_text_changed: Option<Box<dyn FnMut(&str)>>,
}

impl TextBox {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            placeholder: String::new(),
            cursor_position: 0,
            selection_start: 0,
            selection_end: 0,
            multiline: false,
            read_only: false,
            password: false,
            max_length: None,
            on_text_changed: None,
        }
    }

    pub fn with_text(text: &str) -> Self {
        Self {
            text: text.to_string(),
            ..Self::new()
        }
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor_position = self.text.len();
        if let Some(ref mut f) = self.on_text_changed {
            f(text);
        }
    }

    pub fn insert_char(&mut self, ch: char) -> LwsResult {
        if self.read_only {
            return LwsResult::InvalidState;
        }
        if let Some(max) = self.max_length {
            if self.text.len() >= max {
                return LwsResult::InvalidState;
            }
        }
        self.text.insert(self.cursor_position, ch);
        self.cursor_position += 1;
        if let Some(ref mut f) = self.on_text_changed {
            f(&self.text);
        }
        LwsResult::Success
    }

    pub fn delete_backward(&mut self) {
        if self.read_only || self.cursor_position == 0 {
            return;
        }
        self.text.remove(self.cursor_position - 1);
        self.cursor_position -= 1;
        if let Some(ref mut f) = self.on_text_changed {
            f(&self.text);
        }
    }

    pub fn delete_forward(&mut self) {
        if self.read_only || self.cursor_position >= self.text.len() {
            return;
        }
        self.text.remove(self.cursor_position);
        if let Some(ref mut f) = self.on_text_changed {
            f(&self.text);
        }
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
                if self.cursor_position < self.text.len() {
                    self.cursor_position += 1;
                }
                EventResponse::Handled
            }
            KeyCode::Home => {
                self.cursor_position = 0;
                EventResponse::Handled
            }
            KeyCode::End => {
                self.cursor_position = self.text.len();
                EventResponse::Handled
            }
            KeyCode::Enter if self.multiline => {
                let _ = self.insert_char('\n');
                EventResponse::Handled
            }
            _ => EventResponse::Unhandled,
        }
    }
}

impl Default for TextBox {
    fn default() -> Self {
        Self::new()
    }
}

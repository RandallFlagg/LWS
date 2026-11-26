//! Image control — displays a bitmap at a fixed size.

use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::LogicalSize;

/// Image — displays a bitmap at a configurable size.
pub struct Image {
    pub base: BaseControl,
    pub size: i32,
    pub has_bitmap: bool,
}

impl Image {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(32, 32),
            size: 32,
            has_bitmap: false,
        }
    }

    pub fn set_bitmap(&mut self, has_bitmap: bool) {
        self.has_bitmap = has_bitmap;
        if has_bitmap {
            self.base.width = self.size;
            self.base.height = self.size;
        } else {
            self.base.width = 0;
            self.base.height = 0;
        }
    }

    pub fn set_size(&mut self, size: i32) {
        self.size = size;
        if self.has_bitmap {
            self.base.width = size;
            self.base.height = size;
        }
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    pub fn has_bitmap(&self) -> bool {
        self.has_bitmap
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for Image {
    fn desired_size(&self) -> LogicalSize {
        if self.has_bitmap {
            LogicalSize::new(self.size, self.size)
        } else {
            LogicalSize::new(0, 0)
        }
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(0, 0)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, _event: &AnyEvent) -> EventResponse {
        EventResponse::Unhandled
    }

    fn paint(&self) {
        // Image rendering handled by canvas backend
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
    }

    fn is_visible(&self) -> bool {
        self.base.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
    }
}

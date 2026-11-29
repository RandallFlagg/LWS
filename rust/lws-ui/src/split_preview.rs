//! SplitPreview — a split container with panes, side-by-side or stacked.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use crate::layout::SplitPanel;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::LogicalSize;

/// SplitPreview — splits content into panes, side-by-side or stacked.
pub struct SplitPreview {
    pub base: BaseControl,
    pub split: SplitPanel,
    pub side_by_side: bool,
}

/// Handle to a divider within a SplitPreview, providing access to its parent SplitPanel.
pub struct DividerHandle<'a> {
    split_panel: &'a SplitPanel,
}

impl<'a> DividerHandle<'a> {
    pub fn parent(&self) -> &SplitPanel {
        self.split_panel
    }
}

impl SplitPreview {
    pub fn new(first: Box<dyn Control>, second: Box<dyn Control>) -> Self {
        let mut split = SplitPanel::new();
        split.vertical = true;
        split.set_first(first);
        split.set_second(second);

        Self {
            base: BaseControl::new(400, 300),
            split,
            side_by_side: true,
        }
    }

    pub fn divider(&self, _index: usize) -> DividerHandle<'_> {
        DividerHandle {
            split_panel: &self.split,
        }
    }

    pub fn set_side_by_side(&mut self, side_by_side: bool) {
        self.side_by_side = side_by_side;
        self.split.vertical = side_by_side;
        self.split
            .set_rect(self.base.x, self.base.y, self.base.width, self.base.height);
    }

    pub fn prefers_side_by_side(&self) -> bool {
        self.base.width > self.base.height
    }

    pub fn reset_split(&mut self) {
        self.split
            .set_rect(self.base.x, self.base.y, self.base.width, self.base.height);
        self.split.divider_position = self.base.width / 2;
    }
}

impl Default for SplitPreview {
    fn default() -> Self {
        Self::new(
            Box::new(crate::panel::Panel::new()),
            Box::new(crate::panel::Panel::new()),
        )
    }
}

impl Control for SplitPreview {
    fn desired_size(&self) -> LogicalSize {
        self.split.desired_size()
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(80, 60)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.split.set_rect(x, y, width, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        self.split.handle_event(event)
    }

    fn paint(&self, canvas: &dyn Canvas) {
        self.split.paint(canvas);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Button;

    #[test]
    fn split_preview_default() {
        let sp = SplitPreview::new(Box::new(Button::new("A")), Box::new(Button::new("B")));
        assert!(sp.side_by_side);
    }

    #[test]
    fn split_preview_set_side_by_side() {
        let mut sp = SplitPreview::new(Box::new(Button::new("A")), Box::new(Button::new("B")));
        sp.set_side_by_side(false);
        assert!(!sp.side_by_side);
    }

    #[test]
    fn split_preview_reset_split() {
        let mut sp = SplitPreview::new(Box::new(Button::new("A")), Box::new(Button::new("B")));
        sp.set_rect(0, 0, 400, 300);
        sp.reset_split();
        assert_eq!(sp.split.divider_position, 200);
    }
}

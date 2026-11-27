//! StackPanel container — lays out child controls vertically or horizontally.

use crate::control::{BaseControl, Control};
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::LogicalSize;

/// Stack direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum StackDirection {
    #[default]
    Vertical,
    Horizontal,
}

/// StackPanel — a container that stacks child controls vertically or horizontally.
pub struct StackPanel {
    pub base: BaseControl,
    pub direction: StackDirection,
    pub children: Vec<Box<dyn Control>>,
    pub spacing: i32,
}

impl StackPanel {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(200, 200),
            direction: StackDirection::Vertical,
            children: Vec::new(),
            spacing: 4,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.children.push(child);
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }

    pub fn set_spacing(&mut self, spacing: i32) {
        self.spacing = spacing;
    }

    pub fn spacing(&self) -> i32 {
        self.spacing
    }

    fn layout_children(&mut self) {
        let (x, y, width, height) = self.base.rect();
        let mut cursor = if self.direction == StackDirection::Vertical {
            y
        } else {
            x
        };

        for child in &mut self.children {
            let desired = child.desired_size();
            if self.direction == StackDirection::Vertical {
                child.set_rect(x, cursor, width, desired.y);
                cursor += desired.y + self.spacing;
            } else {
                child.set_rect(cursor, y, desired.x, height);
                cursor += desired.x + self.spacing;
            }
        }
    }
}

impl Default for StackPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for StackPanel {
    fn desired_size(&self) -> LogicalSize {
        let mut total_w = 0;
        let mut total_h = 0;

        for child in &self.children {
            let desired = child.desired_size();
            if self.direction == StackDirection::Vertical {
                total_w = total_w.max(desired.x);
                total_h += desired.y + self.spacing;
            } else {
                total_w += desired.x + self.spacing;
                total_h = total_h.max(desired.y);
            }
        }

        if !self.children.is_empty() {
            if self.direction == StackDirection::Vertical {
                total_h -= self.spacing;
            } else {
                total_w -= self.spacing;
            }
        }

        LogicalSize::new(total_w.max(self.base.width), total_h.max(self.base.height))
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(20, 20)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout_children();
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        for child in &mut self.children {
            if child.handle_event(event) == EventResponse::Handled {
                return EventResponse::Handled;
            }
        }
        EventResponse::Unhandled
    }

    fn paint(&self) {
        // StackPanel rendering handled by canvas backend
        for child in &self.children {
            child.paint();
        }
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
    use lws_core::window_types::LogicalSize;

    #[test]
    fn stackpanel_default_properties() {
        let panel = StackPanel::new();
        assert_eq!(panel.direction, StackDirection::Vertical);
        assert_eq!(panel.spacing, 4);
        assert_eq!(panel.child_count(), 0);
    }

    #[test]
    fn stackpanel_add_child() {
        let mut panel = StackPanel::new();
        panel.add_child(Box::new(crate::label::Label::new("Test")));
        assert_eq!(panel.child_count(), 1);
    }

    #[test]
    fn stackpanel_desired_size_vertical() {
        let mut panel = StackPanel::new();
        panel.add_child(Box::new(crate::label::Label::new("Short")));
        panel.add_child(Box::new(crate::label::Label::new(
            "A much longer label text",
        )));

        let size = panel.desired_size();
        assert!(size.y > 40); // Two labels + spacing
        assert!(size.x > 0);
    }

    #[test]
    fn stackpanel_horizontal_direction() {
        let mut panel = StackPanel::new();
        panel.direction = StackDirection::Horizontal;
        panel.add_child(Box::new(crate::label::Label::new("A")));
        panel.add_child(Box::new(crate::label::Label::new("BB")));

        let size = panel.desired_size();
        assert!(size.x > 40); // Two labels + spacing
    }

    #[test]
    fn stackpanel_set_spacing() {
        let mut panel = StackPanel::new();
        panel.set_spacing(10);
        assert_eq!(panel.spacing(), 10);
    }

    #[test]
    fn stackpanel_rect_roundtrip() {
        let mut panel = StackPanel::new();
        panel.set_rect(10, 20, 200, 300);
        assert_eq!(panel.rect(), (10, 20, 200, 300));
    }

    #[test]
    fn stackpanel_event_propagation() {
        let mut panel = StackPanel::new();
        panel.add_child(Box::new(crate::label::Label::new("Test")));

        // Label doesn't handle Paint events, so this should be Unhandled
        let result = panel.handle_event(&AnyEvent::Paint(lws_core::event::Paint));
        assert_eq!(result, EventResponse::Unhandled);
    }
}

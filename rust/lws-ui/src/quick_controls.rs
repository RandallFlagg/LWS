//! QuickControls — compact two-row arrangement when wide, stacked when narrow.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use crate::stack_panel::StackDirection;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// QuickControls — stacks children vertically when narrow, two-row layout when wide.
pub struct QuickControls {
    pub base: BaseControl,
    pub children: Vec<Box<dyn Control>>,
    pub spacing: i32,
}

impl QuickControls {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(360, 80),
            children: Vec::new(),
            spacing: 6,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.children.push(child);
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }
}

impl Default for QuickControls {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for QuickControls {
    fn desired_size(&self) -> LogicalSize {
        // Approximate: sum of children for vertical stack
        let mut total_w = 0;
        let mut total_h = 0;
        for child in &self.children {
            let desired = child.desired_size();
            total_w = total_w.max(desired.x);
            total_h += desired.y + self.spacing;
        }
        if !self.children.is_empty() {
            total_h -= self.spacing;
        }
        LogicalSize::new(total_w.max(self.base.width), total_h.max(self.base.height))
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(60, 40)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout(width);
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

    fn paint(&self, canvas: &dyn Canvas) {
        for child in &self.children {
            child.paint(canvas);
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

impl QuickControls {
    fn layout(&mut self, width: i32) {
        if width < 360 {
            // Stack vertically
            let mut cy = self.base.y;
            for child in &mut self.children {
                let desired = child.desired_size();
                child.set_rect(self.base.x, cy, width, desired.y);
                cy += desired.y + self.spacing;
            }
        } else {
            // Two-row layout
            if self.children.is_empty() {
                return;
            }
            let first = self.children[0]
                .desired_size()
                .y
                .max(self.children.get(3).map_or(0, |c| c.desired_size().y));
            let second = self
                .children
                .get(1)
                .map_or(0, |c| c.desired_size().y)
                .max(self.children.get(2).map_or(0, |c| c.desired_size().y));

            self.children[0].set_rect(self.base.x, self.base.y, width.saturating_sub(126), first);
            if self.children.len() > 3 {
                self.children[3].set_rect(
                    self.base.x + width.saturating_sub(120),
                    self.base.y,
                    120,
                    first,
                );
            }
            if self.children.len() > 1 {
                self.children[1].set_rect(
                    self.base.x,
                    self.base.y + first + self.spacing,
                    70,
                    second,
                );
            }
            if self.children.len() > 2 {
                self.children[2].set_rect(
                    self.base.x + 78,
                    self.base.y + first + self.spacing,
                    width.saturating_sub(78),
                    second,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Button;

    #[test]
    fn quick_controls_add_child() {
        let mut qc = QuickControls::new();
        qc.add_child(Box::new(Button::new("A")));
        assert_eq!(qc.child_count(), 1);
    }

    #[test]
    fn quick_controls_rect_roundtrip() {
        let mut qc = QuickControls::new();
        qc.set_rect(10, 20, 300, 200);
        assert_eq!(qc.rect(), (10, 20, 300, 200));
    }
}

//! Panel container — a bordered background container for child controls.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

/// Panel — a bordered background container.
pub struct Panel {
    pub base: BaseControl,
    pub background: Color,
    pub border_color: Color,
    pub border_thickness: i32,
    pub padding: i32,
    pub paint_background: bool,
    pub children: Vec<Box<dyn Control>>,
}

impl Panel {
    pub fn new() -> Self {
        Self {
            base: BaseControl::new(200, 200),
            background: Color::new(255, 255, 255, 255),
            border_color: Color::new(200, 200, 200, 255),
            border_thickness: 1,
            padding: 0,
            paint_background: true,
            children: Vec::new(),
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.children.push(child);
    }

    /// Replaces all children with a single child, matching C++ `Panel::SetContent`.
    pub fn set_content(&mut self, child: Box<dyn Control>) {
        self.children.clear();
        self.children.push(child);
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }

    pub fn set_background(&mut self, color: Color) {
        self.background = color;
    }

    pub fn set_border(&mut self, color: Color, thickness: i32) {
        self.border_color = color;
        self.border_thickness = thickness;
    }

    pub fn set_padding(&mut self, padding: i32) {
        self.padding = padding;
    }

    pub fn set_paint_background(&mut self, paint_background: bool) {
        self.paint_background = paint_background;
    }

    fn layout_children(&mut self) {
        let (x, y, width, height) = self.base.rect();
        let inner_x = x + self.border_thickness;
        let inner_y = y + self.border_thickness;
        let inner_width = width.saturating_sub(2 * self.border_thickness);
        let inner_height = height.saturating_sub(2 * self.border_thickness);

        let mut cursor_y = inner_y;
        for child in &mut self.children {
            let desired = child.desired_size();
            child.set_rect(inner_x, cursor_y, inner_width, desired.y);
            cursor_y += desired.y + 4;
        }
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for Panel {
    fn desired_size(&self) -> LogicalSize {
        let mut total_w = 0;
        let mut total_h = 0;

        for child in &self.children {
            let desired = child.desired_size();
            total_w = total_w.max(desired.x);
            total_h += desired.y + 4;
        }

        if !self.children.is_empty() {
            total_h -= 4;
        }

        let border = 2 * self.border_thickness;
        LogicalSize::new(
            total_w.max(self.base.width) + border,
            total_h.max(self.base.height) + border,
        )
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

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        if self.paint_background {
            let rect = Rect::new(
                Point::new(self.base.x, self.base.y),
                LogicalSize::new(self.base.width, self.base.height),
            );
            let _ = canvas.fill_rect(rect, self.background);
            let _ = canvas.draw_rect(rect, self.border_color, self.border_thickness as f64);
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use lws_core::event::Paint;

    #[test]
    fn panel_default_properties() {
        let panel = Panel::new();
        assert_eq!(panel.child_count(), 0);
        assert_eq!(panel.border_thickness, 1);
        assert!(panel.base.enabled);
    }

    #[test]
    fn panel_add_child() {
        let mut panel = Panel::new();
        panel.add_child(Box::new(crate::label::Label::new("Test")));
        assert_eq!(panel.child_count(), 1);
    }

    #[test]
    fn panel_set_background_and_border() {
        let mut panel = Panel::new();
        panel.set_background(lws_core::bitmap::Color::new(240, 240, 240, 255));
        panel.set_border(lws_core::bitmap::Color::new(100, 100, 100, 255), 2);
        assert_eq!(panel.border_thickness, 2);
    }

    #[test]
    fn panel_set_padding() {
        let mut panel = Panel::new();
        assert_eq!(panel.padding, 0);
        panel.set_padding(12);
        assert_eq!(panel.padding, 12);
    }

    #[test]
    fn panel_rect_roundtrip() {
        let mut panel = Panel::new();
        panel.set_rect(10, 20, 200, 300);
        assert_eq!(panel.rect(), (10, 20, 200, 300));
    }

    #[test]
    fn panel_event_propagation() {
        let mut panel = Panel::new();
        panel.add_child(Box::new(crate::label::Label::new("Test")));

        let result = panel.handle_event(&AnyEvent::Paint(Paint));
        assert_eq!(result, EventResponse::Unhandled);
    }

    #[test]
    fn panel_set_paint_background() {
        let mut panel = Panel::new();
        assert!(panel.paint_background);
        panel.set_paint_background(false);
        assert!(!panel.paint_background);
    }

    #[test]
    fn panel_set_content_replaces_children() {
        let mut panel = Panel::new();
        panel.add_child(Box::new(crate::label::Label::new("First")));
        panel.add_child(Box::new(crate::label::Label::new("Second")));
        assert_eq!(panel.child_count(), 2);
        panel.set_content(Box::new(crate::label::Label::new("Only")));
        assert_eq!(panel.child_count(), 1);
    }
}

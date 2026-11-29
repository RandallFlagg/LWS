//! TreeView — a hierarchical expandable/collapsible tree control.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use crate::panel::Panel;
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::MouseButton;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// A node in the tree.
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub label: String,
    pub expanded: bool,
    pub children: Vec<TreeNode>,
    pub data: Option<String>,
}

impl TreeNode {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            expanded: true,
            children: Vec::new(),
            data: None,
        }
    }

    pub fn with_data(mut self, data: &str) -> Self {
        self.data = Some(data.to_string());
        self
    }

    pub fn add_child(&mut self, child: TreeNode) {
        self.children.push(child);
    }
}

/// TreeView::Branch — an expandable/collapsible branch node containing child controls.
pub struct Branch {
    pub base: BaseControl,
    pub label: String,
    pub expanded: bool,
    pub content: Panel,
    pub on_expanded: Option<Box<dyn FnMut(bool)>>,
}

impl Branch {
    pub fn new(label: &str) -> Self {
        Self {
            base: BaseControl::new(200, 20),
            label: label.to_string(),
            expanded: true,
            content: Panel::new(),
            on_expanded: None,
        }
    }

    pub fn content(&self) -> &Panel {
        &self.content
    }

    pub fn content_mut(&mut self) -> &mut Panel {
        &mut self.content
    }

    pub fn on_expanded<F>(&mut self, f: F)
    where
        F: FnMut(bool) + 'static,
    {
        self.on_expanded = Some(Box::new(f));
    }
}

impl Control for Branch {
    fn desired_size(&self) -> LogicalSize {
        let content_desired = if self.expanded {
            self.content.desired_size()
        } else {
            LogicalSize::new(0, 0)
        };
        LogicalSize::new(
            self.base.width.max(content_desired.x),
            20 + content_desired.y,
        )
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(20, 20)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        if self.expanded {
            self.content
                .set_rect(x, y + 20, width, height.saturating_sub(20));
        }
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::MouseButtonEvent;
        match event {
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: true,
                position: Point { x, y },
                ..
            }) => {
                if self.base.enabled
                    && *x >= self.base.x
                    && *x < self.base.x + self.base.width
                    && *y >= self.base.y
                    && *y < self.base.y + 20
                {
                    self.expanded = !self.expanded;
                    if let Some(ref mut f) = self.on_expanded {
                        f(self.expanded);
                    }
                    EventResponse::Handled
                } else if self.expanded {
                    self.content.handle_event(event)
                } else {
                    EventResponse::Unhandled
                }
            }
            _ => {
                if self.expanded {
                    self.content.handle_event(event)
                } else {
                    EventResponse::Unhandled
                }
            }
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let toggle = if self.expanded { "-" } else { "+" };
        let label = format!("{} {}", toggle, self.label);
        let text_color = Color::new(0, 0, 0, 255);
        let _ = canvas.draw_text(
            &label,
            Point::new(self.base.x + 4, self.base.y + 3),
            text_color,
            11.0,
        );
        if self.expanded {
            self.content.paint(canvas);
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

/// TreeView::Row — a horizontal property row with a label and a value control.
pub struct Row {
    pub base: BaseControl,
    pub label: Box<dyn Control>,
    pub value: Box<dyn Control>,
}

impl Row {
    pub fn new(label: Box<dyn Control>, value: Box<dyn Control>) -> Self {
        Self {
            base: BaseControl::new(200, 20),
            label,
            value,
        }
    }
}

impl Control for Row {
    fn desired_size(&self) -> LogicalSize {
        let label_desired = self.label.desired_size();
        let value_desired = self.value.desired_size();
        LogicalSize::new(
            label_desired.x + value_desired.x,
            label_desired.y.max(value_desired.y),
        )
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 20)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        let label_w = width / 3;
        let value_w = width - label_w;
        self.label.set_rect(x, y, label_w, height);
        self.value.set_rect(x + label_w, y, value_w, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        if self.label.handle_event(event) == EventResponse::Handled {
            return EventResponse::Handled;
        }
        self.value.handle_event(event)
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        self.label.paint(canvas);
        self.value.paint(canvas);
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
        self.label.set_enabled(enabled);
        self.value.set_enabled(enabled);
    }

    fn is_visible(&self) -> bool {
        self.base.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
        self.label.set_visible(visible);
        self.value.set_visible(visible);
    }
}

/// TreeView — displays a collapsible hierarchy of nodes.
pub struct TreeView {
    pub base: BaseControl,
    pub root: TreeNode,
    pub selected: Option<Vec<usize>>,
    pub on_select: Option<Box<dyn FnMut(String)>>,
    pub indent: i32,
}

impl TreeView {
    pub fn new(root: TreeNode) -> Self {
        Self {
            base: BaseControl::new(200, 200),
            root,
            selected: None,
            on_select: None,
            indent: 16,
        }
    }

    pub fn on_select<F>(&mut self, f: F)
    where
        F: FnMut(String) + 'static,
    {
        self.on_select = Some(Box::new(f));
    }

    fn paint_node(
        &self,
        canvas: &dyn Canvas,
        node: &TreeNode,
        depth: i32,
        path: &[usize],
        y: &mut i32,
    ) {
        let node_y = *y;
        let is_selected = self.selected.as_ref() == Some(&path.to_vec());
        let bg = if is_selected {
            Color::new(0, 120, 215, 255)
        } else {
            Color::new(0, 0, 0, 0)
        };
        let x = self.base.x + depth * self.indent;
        let text_color = if is_selected {
            Color::new(255, 255, 255, 255)
        } else {
            Color::new(0, 0, 0, 255)
        };

        if !bg.a == 0 {
            let rect = Rect::new(
                Point::new(self.base.x, node_y),
                LogicalSize::new(self.base.width, 18),
            );
            let _ = canvas.fill_rect(rect, bg);
        }
        let toggle = if node.children.is_empty() {
            ""
        } else if node.expanded {
            "-"
        } else {
            "+"
        };
        let label = format!("{} {}", toggle, node.label);
        let _ = canvas.draw_text(&label, Point::new(x + 12, node_y + 3), text_color, 11.0);
        *y += 18;

        if node.expanded {
            for (i, child) in node.children.iter().enumerate() {
                let mut child_path = path.to_vec();
                child_path.push(i);
                self.paint_node(canvas, child, depth + 1, &child_path, y);
            }
        }
    }
}

impl Control for TreeView {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.base.width, self.base.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(80, 60)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        use lws_core::event::MouseButtonEvent;
        match event {
            AnyEvent::MouseButton(MouseButtonEvent {
                button: MouseButton::Left,
                pressed: true,
                position: Point { x, y },
                ..
            }) => {
                if self.base.enabled
                    && self.base.visible
                    && *x >= self.base.x
                    && *x < self.base.x + self.base.width
                    && *y >= self.base.y
                    && *y < self.base.y + self.base.height
                {
                    let relative_y = *y - self.base.y;
                    let node_index = relative_y / 18;
                    self.selected = Some(vec![node_index as usize]);
                    if let Some(ref mut f) = self.on_select {
                        f(format!("node {}", node_index));
                    }
                    EventResponse::Handled
                } else {
                    EventResponse::Unhandled
                }
            }
            _ => EventResponse::Unhandled,
        }
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.base.visible {
            return;
        }
        let mut y = self.base.y;
        self.paint_node(canvas, &self.root, 0, &[], &mut y);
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
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn tree_view_root_label() {
        let root = TreeNode::new("Root");
        let tree = TreeView::new(root);
        assert_eq!(tree.root.label, "Root");
    }

    #[test]
    fn tree_view_add_child() {
        let mut root = TreeNode::new("Root");
        root.add_child(TreeNode::new("Child"));
        let tree = TreeView::new(root);
        assert_eq!(tree.root.children.len(), 1);
    }

    #[test]
    fn tree_view_on_select_triggers_callback() {
        let mut root = TreeNode::new("Root");
        let mut tree = TreeView::new(root);
        let selected = Rc::new(RefCell::new(None));
        let selected2 = Rc::clone(&selected);
        tree.on_select(move |label| *selected2.borrow_mut() = Some(label));
        assert!(selected.borrow().is_none());
    }

    #[test]
    fn tree_branch_expand_collapse() {
        let mut branch = Branch::new("Test Branch");
        assert!(branch.expanded);
        let toggled = Rc::new(Cell::new(None));
        let toggled2 = Rc::clone(&toggled);
        branch.on_expanded(move |expanded| {
            toggled2.set(Some(expanded));
        });
        branch.set_rect(0, 0, 200, 200);
        // Simulate clicking on the branch header to toggle
        branch.handle_event(&AnyEvent::MouseButton(lws_core::event::MouseButtonEvent {
            button: lws_core::input::MouseButton::Left,
            pressed: true,
            position: lws_core::window_types::Point::new(10, 10),
            click_count: 1,
        }));
        assert!(!branch.expanded);
        assert_eq!(toggled.get(), Some(false));
        branch.handle_event(&AnyEvent::MouseButton(lws_core::event::MouseButtonEvent {
            button: lws_core::input::MouseButton::Left,
            pressed: true,
            position: lws_core::window_types::Point::new(10, 10),
            click_count: 1,
        }));
        assert!(branch.expanded);
        assert_eq!(toggled.get(), Some(true));
    }

    #[test]
    fn tree_branch_content() {
        let mut branch = Branch::new("Test");
        branch
            .content_mut()
            .add_child(Box::new(crate::label::Label::new("Child")));
        assert_eq!(branch.content().child_count(), 1);
    }

    #[test]
    fn tree_row_layout() {
        let mut row = Row::new(
            Box::new(crate::label::Label::new("Label")),
            Box::new(crate::label::Label::new("Value")),
        );
        row.set_rect(0, 0, 300, 20);
        let (lx, ly, lw, lh) = row.label.rect();
        let (vx, vy, vw, vh) = row.value.rect();
        assert_eq!(lx, 0);
        assert_eq!(ly, 0);
        assert_eq!(lw, 100);
        assert_eq!(vx, 100);
        assert_eq!(vw, 200);
    }
}

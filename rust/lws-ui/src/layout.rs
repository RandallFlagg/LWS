//! Layout panels: StackPanel, DockPanel, FlowPanel, SplitPanel, Panel.

use crate::control::Control;
use lws_core::window_types::LogicalSize;

/// Base panel with children.
pub struct Panel {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub children: Vec<Box<dyn Control>>,
    pub enabled: bool,
    pub visible: bool,
}

impl Panel {
    pub fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            children: Vec::new(),
            enabled: true,
            visible: true,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.children.push(child);
    }

    pub fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }

    pub fn layout(&mut self) {
        // Default: stack children vertically
        let mut y = self.y;
        for child in &mut self.children {
            let size = child.desired_size();
            child.set_rect(self.x, y, self.width, size.y);
            y += size.y;
        }
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

/// StackPanel — stacks children vertically or horizontally.
pub struct StackPanel {
    pub base: Panel,
    pub vertical: bool,
}

impl StackPanel {
    pub fn new() -> Self {
        Self {
            base: Panel::new(),
            vertical: true,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.base.add_child(child);
    }

    pub fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    pub fn layout(&mut self) {
        if self.vertical {
            let mut y = self.base.y;
            for child in &mut self.base.children {
                let size = child.desired_size();
                child.set_rect(self.base.x, y, self.base.width, size.y);
                y += size.y;
            }
        } else {
            let mut x = self.base.x;
            for child in &mut self.base.children {
                let size = child.desired_size();
                child.set_rect(x, self.base.y, size.x, self.base.height);
                x += size.x;
            }
        }
    }
}

impl Default for StackPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// DockPanel — docks children to edges.
pub struct DockPanel {
    pub base: Panel,
}

impl DockPanel {
    pub fn new() -> Self {
        Self { base: Panel::new() }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.base.add_child(child);
    }

    pub fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    pub fn layout(&mut self) {
        // Simplified: last child fills remaining space
        let mut remaining_x = self.base.x;
        let mut remaining_y = self.base.y;
        let mut remaining_w = self.base.width;
        let mut remaining_h = self.base.height;

        let mut children: Vec<_> = self.base.children.drain(..).collect();
        let last = children.pop();

        for mut child in children.iter_mut() {
            // Dock each child (simplified: stack at top)
            let size = child.desired_size();
            child.set_rect(remaining_x, remaining_y, remaining_w, size.y);
            remaining_y += size.y;
            remaining_h = remaining_h.saturating_sub(size.y);
        }

        if let Some(mut child) = last {
            child.set_rect(remaining_x, remaining_y, remaining_w, remaining_h);
            self.base.children.push(child);
        }
        for child in children.into_iter() {
            self.base.children.push(child);
        }
    }
}

impl Default for DockPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// FlowPanel — wraps children like text.
pub struct FlowPanel {
    pub base: Panel,
}

impl FlowPanel {
    pub fn new() -> Self {
        Self { base: Panel::new() }
    }

    pub fn add_child(&mut self, child: Box<dyn Control>) {
        self.base.add_child(child);
    }

    pub fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    pub fn layout(&mut self) {
        let mut x = self.base.x;
        let mut y = self.base.y;
        let mut row_height = 0;

        for child in &mut self.base.children {
            let size = child.desired_size();
            if x + size.x > self.base.x + self.base.width && x > self.base.x {
                x = self.base.x;
                y += row_height;
                row_height = 0;
            }
            child.set_rect(x, y, size.x, size.y);
            x += size.x;
            row_height = row_height.max(size.y);
        }
    }
}

impl Default for FlowPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// SplitPanel — divides space between two children with a divider.
pub struct SplitPanel {
    pub base: Panel,
    pub first: Option<Box<dyn Control>>,
    pub second: Option<Box<dyn Control>>,
    pub divider_position: i32,
    pub vertical: bool,
    pub divider_size: i32,
}

impl SplitPanel {
    pub fn new() -> Self {
        Self {
            base: Panel::new(),
            first: None,
            second: None,
            divider_position: 100,
            vertical: true,
            divider_size: 4,
        }
    }

    pub fn set_first(&mut self, child: Box<dyn Control>) {
        self.first = Some(child);
    }

    pub fn set_second(&mut self, child: Box<dyn Control>) {
        self.second = Some(child);
    }

    pub fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout();
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    pub fn layout(&mut self) {
        if self.vertical {
            if let Some(ref mut child) = self.first {
                child.set_rect(
                    self.base.x,
                    self.base.y,
                    self.divider_position,
                    self.base.height,
                );
            }
            if let Some(ref mut child) = self.second {
                let x = self.base.x + self.divider_position + self.divider_size;
                let w = self.base.width - self.divider_position - self.divider_size;
                child.set_rect(x, self.base.y, w, self.base.height);
            }
        } else {
            if let Some(ref mut child) = self.first {
                child.set_rect(
                    self.base.x,
                    self.base.y,
                    self.base.width,
                    self.divider_position,
                );
            }
            if let Some(ref mut child) = self.second {
                let y = self.base.y + self.divider_position + self.divider_size;
                let h = self
                    .base
                    .height
                    .saturating_sub(self.divider_position + self.divider_size);
                child.set_rect(self.base.x, y, self.base.width, h);
            }
        }
    }
}

impl Default for SplitPanel {
    fn default() -> Self {
        Self::new()
    }
}

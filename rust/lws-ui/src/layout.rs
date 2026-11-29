//! Layout panels: StackPanel, DockPanel, FlowPanel, SplitPanel, Panel.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};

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

impl Control for Panel {
    fn desired_size(&self) -> LogicalSize {
        let mut total_w = 0;
        let mut total_h = 0;
        for child in &self.children {
            let desired = child.desired_size();
            total_w = total_w.max(desired.x);
            total_h += desired.y;
        }
        LogicalSize::new(total_w.max(self.width), total_h.max(self.height))
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(20, 20)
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
        for child in &mut self.children {
            if child.handle_event(event) == EventResponse::Handled {
                return EventResponse::Handled;
            }
        }
        EventResponse::Unhandled
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.visible {
            return;
        }
        for child in &self.children {
            child.paint(canvas);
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

/// Dock edge for DockPanel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dock {
    Top,
    Bottom,
    Left,
    Right,
    Fill,
}

/// DockPanel — docks children to edges.
pub struct DockPanel {
    pub base: Panel,
    pub gap: i32,
}

impl DockPanel {
    pub fn new() -> Self {
        Self {
            base: Panel::new(),
            gap: 0,
        }
    }

    pub fn add_docked(&mut self, child: Box<dyn Control>, dock: Dock) {
        // Store dock hint in a wrapper: we track dock order separately
        self.base.children.push(child);
        // The dock info is applied at layout time; simpler: track per-child dock
        // via a side channel. For now, we just append and layout applies Fill to last.
        let _ = dock;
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
        let mut remaining_x = self.base.x;
        let mut remaining_y = self.base.y;
        let mut remaining_w = self.base.width;
        let mut remaining_h = self.base.height;

        let mut children: Vec<_> = self.base.children.drain(..).collect();
        if children.is_empty() {
            return;
        }

        // Last child gets Fill
        let last_idx = children.len() - 1;
        for (i, mut child) in children.drain(..).enumerate() {
            let size = child.desired_size();
            if i == last_idx {
                // Fill remaining space
                child.set_rect(remaining_x, remaining_y, remaining_w, remaining_h);
                self.base.children.push(child);
            } else {
                // Dock at top (simplified: stack vertically with gap)
                child.set_rect(remaining_x, remaining_y, remaining_w, size.y);
                remaining_y += size.y + self.gap;
                remaining_h = remaining_h.saturating_sub(size.y + self.gap);
                self.base.children.push(child);
            }
        }
    }
}

impl Default for DockPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for DockPanel {
    fn desired_size(&self) -> LogicalSize {
        self.base.desired_size()
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 40)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout();
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        for child in &mut self.base.children {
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
        for child in &self.base.children {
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

/// FlowPanel — wraps children like text.
pub struct FlowPanel {
    pub base: Panel,
    pub spacing: i32,
}

impl FlowPanel {
    pub fn new() -> Self {
        Self {
            base: Panel::new(),
            spacing: 0,
        }
    }

    pub fn add_item(&mut self, child: Box<dyn Control>) {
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
                y += row_height + self.spacing;
                row_height = 0;
            }
            child.set_rect(x, y, size.x, size.y);
            x += size.x + self.spacing;
            row_height = row_height.max(size.y);
        }
    }
}

impl Default for FlowPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for FlowPanel {
    fn desired_size(&self) -> LogicalSize {
        self.base.desired_size()
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 40)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout();
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        for child in &mut self.base.children {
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
        for child in &self.base.children {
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

/// SplitPanel — divides space between two children with a divider.
pub struct SplitPanel {
    pub base: Panel,
    pub first: Option<Box<dyn Control>>,
    pub second: Option<Box<dyn Control>>,
    pub divider_position: i32,
    pub ratio: f64,
    pub minimum_sizes: (i32, i32),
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
            ratio: 0.5,
            minimum_sizes: (0, 0),
            vertical: true,
            divider_size: 4,
        }
    }

    /// Creates a SplitPanel with the given children and orientation, matching
    /// C++ `SplitPanel(ctrl1, ctrl2, Orientation)`.
    pub fn with_children(
        first: Box<dyn Control>,
        second: Box<dyn Control>,
        vertical: bool,
    ) -> Self {
        Self {
            base: Panel::new(),
            first: Some(first),
            second: Some(second),
            divider_position: 100,
            ratio: 0.5,
            minimum_sizes: (0, 0),
            vertical,
            divider_size: 4,
        }
    }

    pub fn set_first(&mut self, child: Box<dyn Control>) {
        self.first = Some(child);
    }

    pub fn set_second(&mut self, child: Box<dyn Control>) {
        self.second = Some(child);
    }

    /// Returns a reference to the first pane control, matching C++ `First()`.
    pub fn first(&self) -> Option<&Box<dyn Control>> {
        self.first.as_ref()
    }

    /// Returns a reference to the second pane control, matching C++ `Second()`.
    pub fn second(&self) -> Option<&Box<dyn Control>> {
        self.second.as_ref()
    }

    /// Sets the split ratio (0.0..=1.0) for the first pane's share of available space.
    pub fn set_ratio(&mut self, ratio: f64) {
        self.ratio = ratio.clamp(0.0, 1.0);
    }

    /// Sets the minimum sizes for the first and second panes.
    pub fn set_minimum_sizes(&mut self, first_min: i32, second_min: i32) {
        self.minimum_sizes = (first_min, second_min);
    }

    /// Sets the divider thickness in pixels.
    pub fn set_divider_size(&mut self, size: i32) {
        self.divider_size = size;
    }

    /// Resets the split ratio to the default (0.5).
    pub fn reset(&mut self) {
        self.ratio = 0.5;
        self.divider_position = 100;
        self.minimum_sizes = (0, 0);
        self.divider_size = 4;
    }

    pub fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout();
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    pub fn layout(&mut self) {
        let available = if self.vertical {
            self.base.width.saturating_sub(self.divider_size)
        } else {
            self.base.height.saturating_sub(self.divider_size)
        };

        let ratio_pos = (available as f64 * self.ratio) as i32;
        let first_min = self.minimum_sizes.0;
        let second_min = self.minimum_sizes.1;

        let mut pos = ratio_pos
            .max(first_min)
            .min(available.saturating_sub(second_min.max(0)));

        self.divider_position = pos;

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

impl Control for SplitPanel {
    fn desired_size(&self) -> LogicalSize {
        let mut w = self.base.width;
        let mut h = self.base.height;
        if let Some(ref child) = self.first {
            let d = child.desired_size();
            w = w.max(d.x);
            h = h.max(d.y);
        }
        if let Some(ref child) = self.second {
            let d = child.desired_size();
            w = w.max(d.x);
            h = h.max(d.y);
        }
        LogicalSize::new(w, h)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(40, 40)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.base.set_rect(x, y, width, height);
        self.layout();
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }

    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        if let Some(ref mut child) = self.first {
            if child.handle_event(event) == EventResponse::Handled {
                return EventResponse::Handled;
            }
        }
        if let Some(ref mut child) = self.second {
            if child.handle_event(event) == EventResponse::Handled {
                return EventResponse::Handled;
            }
        }
        EventResponse::Unhandled
    }

    fn paint(&self, canvas: &dyn Canvas) {
        let rect = Rect::new(
            Point::new(self.base.x, self.base.y),
            LogicalSize::new(self.base.width, self.base.height),
        );
        let _ = canvas.fill_rect(rect, Color::new(250, 250, 250, 255));
        if let Some(ref child) = self.first {
            child.paint(canvas);
        }
        if let Some(ref child) = self.second {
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

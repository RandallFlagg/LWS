//! UIHost — hosts a control tree on a window, manages focus/capture/hover,
//! popups, and rendering through a Canvas.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::input::CursorShape;
use lws_core::result::Result as LwsError;
use lws_core::window_types::{LogicalSize, Point, Rect};
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;

use crate::canvas::{Canvas, FontRole, FontSpec, NullCanvas};
use crate::control::{Control, ControlState};
use crate::theme::{Theme, ThemePreset};

/// Handle to a control within the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlHandle(usize);

impl ControlHandle {
    fn new(id: usize) -> Self {
        Self(id)
    }
}

/// Invalid edit policy for the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum InvalidEditPolicy {
    #[default]
    KeepInvalid,
    Revert,
}

/// Result of finishing an edit phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum EditPhase {
    #[default]
    Preview,
    Commit,
    Cancel,
}

/// Main menu dock position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum MenuDock {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

/// UIHost — owns the root control tree, focus/capture/hover state, popups,
/// and rendering for a window.
pub struct UIHost {
    window: Rc<RefCell<Window>>,
    context: Rc<RefCell<PlatformContext>>,
    theme: RefCell<Theme>,
    popup_style: RefCell<Option<Theme>>,
    canvas: RefCell<Box<dyn Canvas>>,
    root: RefCell<Option<Rc<RefCell<Box<dyn Control + 'static>>>>>,
    popup: RefCell<Option<Rc<RefCell<Box<dyn Control + 'static>>>>>,
    focus: RefCell<Option<ControlHandle>>,
    capture: RefCell<Option<ControlHandle>>,
    hover: RefCell<Option<ControlHandle>>,
    invalid_edit_policy: Cell<InvalidEditPolicy>,
    redraw_on_resize: Cell<bool>,
    layout_dirty: Cell<bool>,
    paint_dirty: Cell<bool>,
    on_error: RefCell<Option<Box<dyn Fn(String)>>>,
}

impl UIHost {
    /// Create a new UIHost bound to a window.
    pub fn new(window: &Rc<RefCell<Window>>, theme: Theme) -> Self {
        let context = window.borrow().context().clone();
        Self {
            window: Rc::clone(window),
            context,
            theme: RefCell::new(theme),
            popup_style: RefCell::new(None),
            canvas: RefCell::new(Box::new(NullCanvas::new(800, 600))),
            root: RefCell::new(None),
            popup: RefCell::new(None),
            focus: RefCell::new(None),
            capture: RefCell::new(None),
            hover: RefCell::new(None),
            invalid_edit_policy: Cell::new(InvalidEditPolicy::KeepInvalid),
            redraw_on_resize: Cell::new(false),
            layout_dirty: Cell::new(true),
            paint_dirty: Cell::new(true),
            on_error: RefCell::new(None),
        }
    }

    /// Set the root control of the host.
    pub fn set_root(&self, root: Box<dyn Control + 'static>) {
        *self.root.borrow_mut() = Some(Rc::new(RefCell::new(root)));
        self.layout_dirty.set(true);
        self.paint_dirty.set(true);
    }

    /// Get the root control.
    pub fn root(&self) -> Option<Rc<RefCell<Box<dyn Control + 'static>>>> {
        self.root.borrow().clone()
    }

    /// Get the window.
    pub fn window(&self) -> Rc<RefCell<Window>> {
        Rc::clone(&self.window)
    }

    /// Get the current theme.
    pub fn style(&self) -> Theme {
        *self.theme.borrow()
    }

    /// Set the theme.
    pub fn set_theme(&self, theme: Theme) {
        *self.theme.borrow_mut() = theme;
        self.paint_dirty.set(true);
    }

    /// Get the canvas size.
    pub fn canvas_size(&self) -> LogicalSize {
        self.canvas.borrow().size()
    }

    /// Replace the canvas used for painting (e.g. a software raster canvas).
    pub fn set_canvas(&self, canvas: Box<dyn Canvas>) {
        *self.canvas.borrow_mut() = canvas;
        self.layout_dirty.set(true);
        self.paint_dirty.set(true);
    }

    /// Invalidate the host, requesting a layout recalculation and repaint.
    pub fn invalidate(&self, recalculate_layout: bool) {
        if recalculate_layout {
            self.layout_dirty.set(true);
        }
        self.paint_dirty.set(true);
    }

    /// Update the host — run layout and prepare for painting.
    pub fn update(&self) {
        if self.layout_dirty.get() {
            self.layout_dirty.set(false);
            if let Some(root) = self.root.borrow().as_ref() {
                let size = self.canvas.borrow().size();
                root.borrow_mut().set_rect(0, 0, size.x, size.y);
                root.borrow().desired_size(); // trigger measurement
            }
        }
        if self.paint_dirty.get() {
            self.paint_dirty.set(false);
            self.render();
        }
    }

    /// Render the current frame.
    pub fn render(&self) {
        let canvas = &**self.canvas.borrow();
        let size = canvas.size();
        let _ = canvas.begin_frame();
        let _ = canvas.clear(self.theme.borrow().background);
        if let Some(root) = self.root.borrow().as_ref() {
            root.borrow().paint(canvas);
        }
        if let Some(popup) = self.popup.borrow().as_ref() {
            popup.borrow().paint(canvas);
        }
        let _ = canvas.end_frame();
        if let Some(bitmap) = canvas.frame_bitmap() {
            let _ = self.window.borrow().present_bitmap(
                &bitmap.data,
                bitmap.width,
                bitmap.height,
                bitmap.stride,
            );
        }
    }

    /// Set redraw-on-resize behavior.
    pub fn set_redraw_on_resize(&self, enabled: bool) {
        self.redraw_on_resize.set(enabled);
    }

    /// Whether redraw-on-resize is enabled.
    pub fn redraw_on_resize(&self) -> bool {
        self.redraw_on_resize.get()
    }

    /// Set invalid edit policy.
    pub fn set_invalid_edit_policy(&self, policy: InvalidEditPolicy) {
        self.invalid_edit_policy.set(policy);
    }

    /// Get invalid edit policy.
    pub fn get_invalid_edit_policy(&self) -> InvalidEditPolicy {
        self.invalid_edit_policy.get()
    }

    /// Set error callback.
    pub fn on_error<F>(&self, f: F)
    where
        F: Fn(String) + 'static,
    {
        *self.on_error.borrow_mut() = Some(Box::new(f));
    }

    /// Report an error.
    pub fn report_error(&self, message: String) {
        if let Some(f) = self.on_error.borrow().as_ref() {
            f(message);
        }
    }

    /// Set popup style.
    pub fn set_popup_style(&self, style: Theme) {
        *self.popup_style.borrow_mut() = Some(style);
    }

    /// Get popup style (or default theme).
    pub fn popup_style(&self) -> Theme {
        self.popup_style
            .borrow()
            .clone()
            .unwrap_or_else(|| *self.theme.borrow())
    }

    /// Handle an event from the platform.
    pub fn handle_event(&self, event: &AnyEvent) -> EventResponse {
        if let Some(root) = self.root.borrow().as_ref() {
            root.borrow_mut().handle_event(event)
        } else {
            EventResponse::Unhandled
        }
    }

    /// Set focus to a control.
    pub fn focus(&self, handle: ControlHandle) {
        *self.focus.borrow_mut() = Some(handle);
    }

    /// Get current focus handle.
    pub fn get_focus(&self) -> Option<ControlHandle> {
        *self.focus.borrow()
    }

    /// Set capture.
    pub fn capture(&self, handle: ControlHandle) {
        *self.capture.borrow_mut() = Some(handle);
    }

    /// Release capture.
    pub fn release_capture(&self) {
        *self.capture.borrow_mut() = None;
    }

    /// Set hover.
    pub fn hover(&self, handle: ControlHandle) {
        *self.hover.borrow_mut() = Some(handle);
    }

    /// Check if a control is focused.
    pub fn is_focused(&self, handle: ControlHandle) -> bool {
        self.focus.borrow().map_or(false, |h| h == handle)
    }

    /// Cancels any pending edit on the root control tree, firing EditPhase::Cancel.
    /// Returns false if any control rejected the cancel.
    pub fn finish(&self, phase: EditPhase) -> bool {
        if let Some(root) = self.root.borrow().as_ref() {
            root.borrow_mut().cancel_edit()
        } else {
            true
        }
    }
}

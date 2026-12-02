//! Window handle — borrows a PlatformContext and provides window operations.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lws_core::bitmap::{Color, WindowIcon};
use lws_core::enums::{ClientSizeLimits, WindowPlacement, WindowSnappingRole, WindowStyleFlags};
use lws_core::event::{AnyEvent, EventCallback, WindowDestroying};
use lws_core::input::CursorShape;
use lws_core::result::Result as LwsError;
use lws_core::window_show_state::WindowShowState;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, Point};
use lws_event::EventConnection;

use crate::backend::{BackendResult, MonitorInfo};
use crate::platform_context::PlatformContext;

/// Convenience type: std::result::Result with LwsError as the error type.
type LwsResult<T> = std::result::Result<T, LwsError>;

/// Window — borrows a PlatformContext and provides window creation, destruction,
/// event listening, and placement operations.
///
/// Mutable fields use interior mutability so all methods take &self.
pub struct Window {
    pub(crate) context: Rc<RefCell<PlatformContext>>,
    created: Cell<bool>,
    title: RefCell<String>,
    mouse_cursor: RefCell<Option<CursorShape>>,
    mouse_cursor_visible: Cell<bool>,
    window_icon: RefCell<Option<WindowIcon>>,
    background_color: RefCell<Color>,
    snapping_role: RefCell<WindowSnappingRole>,
    client_size_limits: RefCell<ClientSizeLimits>,
    styles: RefCell<WindowStyleFlags>,
    placement: RefCell<WindowPlacement>,
    parent: RefCell<Option<Rc<RefCell<Window>>>>,
}

impl Window {
    /// Create a new Window bound to the given context.
    pub fn new(context: &Rc<RefCell<PlatformContext>>) -> Self {
        Self {
            context: Rc::clone(context),
            created: Cell::new(false),
            title: RefCell::new(String::new()),
            mouse_cursor: RefCell::new(None),
            mouse_cursor_visible: Cell::new(true),
            window_icon: RefCell::new(None),
            background_color: RefCell::new(Color::new(255, 255, 255, 255)),
            snapping_role: RefCell::new(WindowSnappingRole::Independent),
            client_size_limits: RefCell::new(ClientSizeLimits::default()),
            styles: RefCell::new(WindowStyleFlags::empty()),
            placement: RefCell::new(WindowPlacement::default()),
            parent: RefCell::new(None),
        }
    }

    /// Create the native window through the backend.
    pub fn create(&self) -> LwsResult<()> {
        if self.created.get() {
            return Err(LwsError::AlreadyCreated);
        }
        // Apply stored placement before creating the native window, so the
        // backend can size the surface before its initial commit (matches C++
        // WindowConfig.clientSize set before Create()).
        {
            let placement = self.placement.borrow();
            if placement.client_size.x > 0 && placement.client_size.y > 0 {
                let ctx = self.context.borrow();
                let backend = ctx.backend.borrow();
                let backend = match backend.as_ref() {
                    Some(b) => b,
                    None => return Err(LwsError::PlatformNotInitialized),
                };
                backend.request_placement(placement.position, Some(placement.client_size))?;
            }
        }
        let result = {
            let ctx = self.context.borrow();
            if !ctx.is_initialized() {
                return Err(LwsError::PlatformNotInitialized);
            }
            let backend = ctx.backend.borrow();
            let backend = match backend.as_ref() {
                Some(b) => b,
                None => return Err(LwsError::PlatformNotInitialized),
            };
            backend.create_window()
        };
        result?;
        self.created.set(true);
        Ok(())
    }

    /// Destroy the native window and disconnect all listeners.
    pub fn destroy(&self) -> LwsResult<()> {
        // Dispatch WindowDestroying before backend destruction, so listeners
        // can observe teardown. native_resources_available is false when the
        // backend is already lost (after a failure).
        {
            let ctx = self.context.borrow();
            if ctx.is_initialized() {
                let backend_lost = ctx.backend.borrow().is_none() || ctx.get_failure().is_some();
                ctx.dispatch(&AnyEvent::WindowDestroying(WindowDestroying {
                    native_resources_available: !backend_lost,
                }));
            }
        }
        {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            if let Some(b) = backend.as_ref() {
                b.destroy_window();
            }
        }
        self.created.set(false);
        Ok(())
    }

    /// Listen for events on this window. Returns a connection handle.
    pub fn listen(&self, callback: EventCallback) -> Option<EventConnection> {
        let ctx = self.context.borrow();
        if ctx.get_failure().is_some() {
            return None;
        }
        let id = ctx.add_listener(callback, false);
        if id == 0 {
            return None;
        }
        Some(EventConnection::new(&ctx.listeners(), id))
    }

    /// Get client-area metrics from the backend.
    pub fn get_client_area_metrics(&self) -> BackendResult<ClientAreaMetrics> {
        let ctx = self.context.borrow();
        if !ctx.is_initialized() {
            return Err(LwsError::PlatformNotInitialized);
        }
        let backend = ctx.backend.borrow();
        let backend = match backend.as_ref() {
            Some(b) => b,
            None => return Err(LwsError::PlatformNotInitialized),
        };
        let metrics = backend.get_client_area_metrics()?;
        drop(backend);
        // After a backend failure, pixel metrics are unavailable.
        if ctx.get_failure().is_some() {
            return Ok(ClientAreaMetrics {
                logical: metrics.logical,
                pixels: None,
            });
        }
        Ok(metrics)
    }

    /// Request window placement.
    pub fn request_placement(
        &self,
        position: Option<Point>,
        client_size: Option<LogicalSize>,
    ) -> BackendResult<()> {
        if position.is_none() && client_size.is_none() {
            return Err(LwsError::InvalidArgument);
        }
        if let Some(size) = client_size {
            if size.x <= 0 || size.y <= 0 {
                return Err(LwsError::InvalidArgument);
            }
        }
        let result = {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            let backend = match backend.as_ref() {
                Some(b) => b,
                None => return Err(LwsError::PlatformNotInitialized),
            };
            backend.request_placement(position, client_size)
        };
        if result.is_ok() {
            if let Some(pos) = position {
                self.placement.borrow_mut().position = Some(pos);
            }
            if let Some(size) = client_size {
                self.placement.borrow_mut().client_size = size;
            }
        }
        result
    }

    /// Get monitor information.
    pub fn get_monitors(&self, allow_refresh: bool) -> BackendResult<Vec<MonitorInfo>> {
        let result = {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            let backend = match backend.as_ref() {
                Some(b) => b,
                None => return Err(LwsError::PlatformNotInitialized),
            };
            backend.get_monitors(allow_refresh)
        };
        result
    }

    /// Request show state change.
    pub fn request_show_state(&self, state: WindowShowState) -> BackendResult<()> {
        let result = {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            let backend = match backend.as_ref() {
                Some(b) => b,
                None => return Err(LwsError::PlatformNotInitialized),
            };
            backend.request_show_state(state)
        };
        result
    }

    /// Present a bitmap to the window.
    pub fn present_bitmap(
        &self,
        buffer: &[u8],
        width: u32,
        height: u32,
        stride: u32,
    ) -> BackendResult<()> {
        let result = {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            let backend = match backend.as_ref() {
                Some(b) => b,
                None => return Err(LwsError::PlatformNotInitialized),
            };
            backend.present_bitmap(buffer, width, height, stride)
        };
        result
    }

    /// Is the window created?
    pub fn is_created(&self) -> bool {
        self.created.get() && self.context.borrow().get_failure().is_none()
    }

    /// Set the mouse cursor shape.
    pub fn set_mouse_cursor(&self, _shape: CursorShape) -> LwsResult<()> {
        if !self.created.get() {
            // Allow setting before create (stored for later)
            *self.mouse_cursor.borrow_mut() = Some(_shape);
            return Ok(());
        }
        let ctx = self.context.borrow();
        if !ctx.is_initialized() {
            return Err(LwsError::PlatformNotInitialized);
        }
        *self.mouse_cursor.borrow_mut() = Some(_shape);
        Ok(())
    }

    /// Set mouse cursor visibility.
    pub fn set_mouse_cursor_visible(&self, _visible: bool) -> LwsResult<()> {
        if !self.created.get() {
            self.mouse_cursor_visible.set(_visible);
            return Ok(());
        }
        let ctx = self.context.borrow();
        if !ctx.is_initialized() {
            return Err(LwsError::PlatformNotInitialized);
        }
        self.mouse_cursor_visible.set(_visible);
        Ok(())
    }

    /// Set the window icon.
    pub fn set_window_icon(&self, _icon: Option<WindowIcon>) -> LwsResult<()> {
        if !self.created.get() {
            *self.window_icon.borrow_mut() = _icon;
            return Ok(());
        }
        let ctx = self.context.borrow();
        if !ctx.is_initialized() {
            return Err(LwsError::PlatformNotInitialized);
        }
        let supports_icon = ctx
            .supports(crate::platform_context::PlatformFeature::WindowIcon)
            .unwrap_or(false);
        if !supports_icon {
            return Err(LwsError::NotSupported);
        }
        *self.window_icon.borrow_mut() = _icon;
        Ok(())
    }

    /// Set client-area size limits.
    pub fn set_client_size_limits(&self, limits: ClientSizeLimits) -> LwsResult<()> {
        if limits.minimum.x < 0
            || limits.minimum.y < 0
            || limits.maximum.x < 0
            || limits.maximum.y < 0
            || limits.maximum.x < limits.minimum.x
            || limits.maximum.y < limits.minimum.y
        {
            return Err(LwsError::InvalidArgument);
        }
        if !self.created.get() {
            self.client_size_limits.replace(limits);
            return Ok(());
        }
        let ctx = self.context.borrow();
        if !ctx.is_initialized() {
            return Err(LwsError::PlatformNotInitialized);
        }
        self.client_size_limits.replace(limits);
        Ok(())
    }

    /// Get client-area size limits.
    pub fn get_client_size_limits(&self) -> ClientSizeLimits {
        self.client_size_limits.borrow().clone()
    }

    /// Get window placement.
    pub fn get_placement(&self) -> WindowPlacement {
        self.placement.borrow().clone()
    }

    /// Set the parent window for child-window relationships.
    pub fn set_parent(&self, parent: Option<&Rc<RefCell<Window>>>) {
        *self.parent.borrow_mut() = parent.map(Rc::clone);
    }

    /// Get the parent window, if any.
    pub fn get_parent(&self) -> Option<Rc<RefCell<Window>>> {
        self.parent.borrow().clone()
    }

    /// Get the platform context.
    pub fn context(&self) -> Rc<RefCell<PlatformContext>> {
        Rc::clone(&self.context)
    }

    /// Create a popup surface for dropdowns, context menus, and submenus.
    pub fn create_popup(
        &self,
        parent_x: i32,
        parent_y: i32,
        width: i32,
        height: i32,
    ) -> LwsResult<()> {
        let ctx = self.context.borrow();
        ctx.create_popup(parent_x, parent_y, width, height)
    }

    /// Set the window title.
    pub fn set_title(&self, title: &str) -> LwsResult<()> {
        *self.title.borrow_mut() = title.to_string();
        Ok(())
    }

    /// Get the window title.
    pub fn get_title(&self) -> String {
        self.title.borrow().clone()
    }

    /// Set window visibility.
    pub fn set_visible(&self, visible: bool) -> LwsResult<()> {
        let state = if visible {
            WindowShowState::Show
        } else {
            WindowShowState::Hide
        };
        self.request_show_state(state).map(|_| ())
    }

    /// Set the window background color.
    pub fn set_background_color(&self, color: Color) -> LwsResult<()> {
        *self.background_color.borrow_mut() = color;
        Ok(())
    }

    /// Get the window background color.
    pub fn get_background_color(&self) -> Color {
        *self.background_color.borrow()
    }

    /// Set the window style flags.
    pub fn set_styles(&self, styles: WindowStyleFlags) -> LwsResult<()> {
        *self.styles.borrow_mut() = styles;
        Ok(())
    }

    /// Get the window style flags.
    pub fn get_styles(&self) -> WindowStyleFlags {
        *self.styles.borrow()
    }

    /// Set the window snapping role.
    pub fn set_snapping_role(&self, role: WindowSnappingRole) -> LwsResult<()> {
        *self.snapping_role.borrow_mut() = role;
        Ok(())
    }

    /// Get the window snapping role.
    pub fn get_snapping_role(&self) -> WindowSnappingRole {
        *self.snapping_role.borrow()
    }

    /// Requests window activation (brings to front). Returns `Ok(())` on success,
    /// `Err(NotSupported)` if the backend cannot activate windows.
    pub fn request_activation(&self) -> LwsResult<()> {
        let _ = self;
        Err(LwsError::NotSupported)
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.destroy();
    }
}

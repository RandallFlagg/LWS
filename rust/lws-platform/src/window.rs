//! Window handle — borrows a PlatformContext and provides window operations.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lws_core::event::EventCallback;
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
    context: Rc<RefCell<PlatformContext>>,
    connection: RefCell<Option<EventConnection>>,
    created: Cell<bool>,
}

impl Window {
    /// Create a new Window bound to the given context.
    pub fn new(context: &Rc<RefCell<PlatformContext>>) -> Self {
        Self {
            context: Rc::clone(context),
            connection: RefCell::new(None),
            created: Cell::new(false),
        }
    }

    /// Create the native window through the backend.
    pub fn create(&self) -> LwsResult<()> {
        if self.created.get() {
            return Err(LwsError::AlreadyCreated);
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
        {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            if let Some(b) = backend.as_ref() {
                b.destroy_window();
            }
        }
        if let Some(mut conn) = self.connection.borrow_mut().take() {
            conn.disconnect();
        }
        self.created.set(false);
        Ok(())
    }

    /// Listen for events on this window. Returns a connection handle.
    pub fn listen(&self, callback: EventCallback) -> Option<EventConnection> {
        let ctx = self.context.borrow();
        let id = ctx.add_listener(callback, false);
        if id == 0 {
            return None;
        }
        let conn = EventConnection::new(&ctx.listeners(), id);
        self.connection.borrow_mut().replace(conn)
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
        backend.get_client_area_metrics()
    }

    /// Request window placement.
    pub fn request_placement(
        &self,
        position: Option<Point>,
        client_size: Option<LogicalSize>,
    ) -> BackendResult<()> {
        let result = {
            let ctx = self.context.borrow();
            let backend = ctx.backend.borrow();
            let backend = match backend.as_ref() {
                Some(b) => b,
                None => return Err(LwsError::PlatformNotInitialized),
            };
            backend.request_placement(position, client_size)
        };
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
        self.created.get()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.destroy();
    }
}

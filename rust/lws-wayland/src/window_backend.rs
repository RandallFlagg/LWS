//! Wayland window backend — connects to the Wayland display, creates a real
//! wl_surface + xdg_toplevel window, presents pixels through wl_shm, and runs
//! the message loop.

use std::cell::{Cell, RefCell};
use std::io::Write;
use std::os::fd::{AsFd, FromRawFd, OwnedFd};

use lws_core::enums::BackendId;
use lws_core::result::Result as LwsError;
use lws_core::window_show_state::WindowShowState;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, PixelSize, Point};
use lws_platform::backend::{Backend, BackendResult, LoopResult, MonitorInfo};

use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    protocol::{wl_buffer, wl_compositor, wl_registry, wl_shm, wl_shm_pool, wl_surface},
};

use wayland_protocols::xdg::shell::client::{
    xdg_popup, xdg_positioner, xdg_surface, xdg_toplevel, xdg_wm_base,
};

/// State accumulated while binding globals and creating the window.
struct WaylandState {
    compositor: Option<wl_compositor::WlCompositor>,
    shell: Option<xdg_wm_base::XdgWmBase>,
    shm: Option<wl_shm::WlShm>,
    surface: Option<wl_surface::WlSurface>,
    xdg_surface: Option<xdg_surface::XdgSurface>,
    toplevel: Option<xdg_toplevel::XdgToplevel>,
    buffer: Option<wl_buffer::WlBuffer>,
    configured: bool,
    close_requested: bool,
    width: i32,
    height: i32,
    // Popup support
    popups: Vec<Popup>,
    // Pending placement requested before create_window.
    pending_size: Option<LogicalSize>,
}

/// A live xdg_popup surface.
struct Popup {
    surface: wl_surface::WlSurface,
    xdg_surface: xdg_surface::XdgSurface,
    positioner: xdg_positioner::XdgPositioner,
    xdg_popup: xdg_popup::XdgPopup,
}

impl Default for WaylandState {
    fn default() -> Self {
        Self {
            compositor: None,
            shell: None,
            shm: None,
            surface: None,
            xdg_surface: None,
            toplevel: None,
            buffer: None,
            configured: false,
            close_requested: false,
            width: 800,
            height: 600,
            popups: Vec::new(),
            pending_size: None,
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for WaylandState {
    fn event(
        state: &mut WaylandState,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qhandle: &QueueHandle<WaylandState>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => {
                    if state.compositor.is_none() {
                        state.compositor =
                            Some(registry.bind::<wl_compositor::WlCompositor, _, _>(
                                name,
                                version.min(4),
                                qhandle,
                                (),
                            ));
                    }
                }
                "xdg_wm_base" => {
                    if state.shell.is_none() {
                        state.shell = Some(registry.bind::<xdg_wm_base::XdgWmBase, _, _>(
                            name,
                            version.min(1),
                            qhandle,
                            (),
                        ));
                    }
                }
                "wl_shm" => {
                    if state.shm.is_none() {
                        state.shm = Some(registry.bind::<wl_shm::WlShm, _, _>(
                            name,
                            version.min(1),
                            qhandle,
                            (),
                        ));
                    }
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for WaylandState {
    fn event(
        _state: &mut WaylandState,
        proxy: &xdg_wm_base::XdgWmBase,
        event: xdg_wm_base::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<WaylandState>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            proxy.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for WaylandState {
    fn event(
        state: &mut WaylandState,
        proxy: &xdg_surface::XdgSurface,
        event: xdg_surface::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<WaylandState>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            proxy.ack_configure(serial);
            state.configured = true;
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for WaylandState {
    fn event(
        state: &mut WaylandState,
        _proxy: &xdg_toplevel::XdgToplevel,
        event: xdg_toplevel::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<WaylandState>,
    ) {
        match event {
            xdg_toplevel::Event::Configure {
                width,
                height,
                states: _,
            } => {
                if width > 0 && height > 0 {
                    state.width = width;
                    state.height = height;
                }
            }
            xdg_toplevel::Event::Close => state.close_requested = true,
            _ => {}
        }
    }
}

delegate_noop!(WaylandState: ignore wl_compositor::WlCompositor);
delegate_noop!(WaylandState: ignore wl_surface::WlSurface);
delegate_noop!(WaylandState: ignore wl_shm::WlShm);
delegate_noop!(WaylandState: ignore wl_shm_pool::WlShmPool);
delegate_noop!(WaylandState: ignore wl_buffer::WlBuffer);
delegate_noop!(WaylandState: ignore xdg_positioner::XdgPositioner);

impl Dispatch<xdg_popup::XdgPopup, ()> for WaylandState {
    fn event(
        state: &mut WaylandState,
        _proxy: &xdg_popup::XdgPopup,
        event: xdg_popup::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<WaylandState>,
    ) {
        match event {
            xdg_popup::Event::Configure {
                x: _,
                y: _,
                width: _,
                height: _,
            } => {
                // Popup geometry configured by compositor; no serial to ack here.
                // The matching xdg_surface.configure will be acked by the xdg_surface handler.
            }
            xdg_popup::Event::PopupDone { .. } => {
                // Popup dismissed by the compositor; remove the most recently created popup.
                if let Some(popup) = state.popups.pop() {
                    let _ = popup.xdg_popup.destroy();
                    let _ = popup.positioner.destroy();
                    let _ = popup.xdg_surface.destroy();
                    let _ = popup.surface.destroy();
                }
            }
            _ => {}
        }
    }
}

/// Wayland window backend implementation.
pub struct WindowBackendWayland {
    connection: RefCell<Option<Connection>>,
    event_queue: RefCell<Option<EventQueue<WaylandState>>>,
    state: RefCell<WaylandState>,
    created: Cell<bool>,
}

impl WindowBackendWayland {
    pub fn new() -> Self {
        Self {
            connection: RefCell::new(None),
            event_queue: RefCell::new(None),
            state: RefCell::new(WaylandState::default()),
            created: Cell::new(false),
        }
    }
}

impl Default for WindowBackendWayland {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WindowBackendWayland {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowBackendWayland")
            .field("created", &self.created.get())
            .finish()
    }
}

impl Backend for WindowBackendWayland {
    fn backend_id(&self) -> BackendId {
        BackendId::Wayland
    }

    fn create_window(&self) -> BackendResult<()> {
        if self.created.get() {
            return Ok(());
        }

        let connection =
            Connection::connect_to_env().map_err(|_| LwsError::PlatformNotInitialized)?;

        let display = connection.display();
        let mut event_queue = connection.new_event_queue();
        let qhandle = event_queue.handle();

        let mut state = self.state.borrow_mut();

        let _registry = display.get_registry(&qhandle, ());
        event_queue
            .roundtrip(&mut *state)
            .map_err(|_| LwsError::Failure)?;

        let compositor = state
            .compositor
            .as_ref()
            .ok_or(LwsError::PlatformNotInitialized)?
            .clone();
        let surface = compositor.create_surface(&qhandle, ());
        state.surface = Some(surface.clone());

        let shell = state
            .shell
            .as_ref()
            .ok_or(LwsError::PlatformNotInitialized)?
            .clone();
        let xdg_surface = shell.get_xdg_surface(&surface, &qhandle, ());
        state.xdg_surface = Some(xdg_surface.clone());

        let toplevel = xdg_surface.get_toplevel(&qhandle, ());
        toplevel.set_title("LWS".into());
        if let Some(size) = state.pending_size.take() {
            toplevel.set_min_size(size.x as i32, size.y as i32);
            toplevel.set_max_size(size.x as i32, size.y as i32);
        }
        state.toplevel = Some(toplevel);

        // Initial commit requests the first xdg configure.
        surface.commit();
        event_queue
            .roundtrip(&mut *state)
            .map_err(|_| LwsError::Failure)?;

        *self.connection.borrow_mut() = Some(connection);
        *self.event_queue.borrow_mut() = Some(event_queue);
        self.created.set(true);

        Ok(())
    }

    fn destroy_window(&self) {
        let mut state = self.state.borrow_mut();
        state.buffer.take();
        state.toplevel.take();
        state.xdg_surface.take();
        state.surface.take();
        state.shell.take();
        state.shm.take();
        state.compositor.take();
        state.close_requested = false;
        // Destroy any remaining popups.
        while let Some(popup) = state.popups.pop() {
            let _ = popup.xdg_popup.destroy();
            let _ = popup.positioner.destroy();
            let _ = popup.xdg_surface.destroy();
            let _ = popup.surface.destroy();
        }
        self.connection.borrow_mut().take();
        self.created.set(false);
    }

    fn run_message_loop(&self) -> LoopResult {
        let mut event_queue = self.event_queue.borrow_mut();
        let mut state = self.state.borrow_mut();

        if state.close_requested {
            return LoopResult::Quit;
        }
        let queue = match event_queue.as_mut() {
            Some(q) => q,
            None => return LoopResult::Failed,
        };
        match queue.blocking_dispatch(&mut *state) {
            Ok(_) => {
                if state.close_requested {
                    LoopResult::Quit
                } else {
                    LoopResult::Continue
                }
            }
            Err(_) => LoopResult::Failed,
        }
    }

    fn process_messages(&self) {
        let mut event_queue = self.event_queue.borrow_mut();
        let mut state = self.state.borrow_mut();
        if let Some(queue) = event_queue.as_mut() {
            let _ = queue.dispatch_pending(&mut *state);
        }
    }

    fn get_client_area_metrics(&self) -> BackendResult<ClientAreaMetrics> {
        let state = self.state.borrow();
        Ok(ClientAreaMetrics {
            logical: LogicalSize::new(state.width, state.height),
            pixels: Some(PixelSize::new(state.width, state.height)),
        })
    }

    fn request_placement(
        &self,
        _position: Option<Point>,
        client_size: Option<LogicalSize>,
    ) -> BackendResult<()> {
        if let Some(size) = client_size {
            self.state.borrow_mut().pending_size = Some(size);
        }
        Ok(())
    }

    fn get_monitors(&self, _allow_refresh: bool) -> BackendResult<Vec<MonitorInfo>> {
        Ok(vec![MonitorInfo {
            name: "wayland-0".to_string(),
            logical_size: LogicalSize::new(1920, 1080),
            pixel_size: PixelSize::new(1920, 1080),
            scale: 1.0,
            is_primary: true,
        }])
    }

    fn request_show_state(&self, _state: WindowShowState) -> BackendResult<()> {
        Ok(())
    }

    fn present_bitmap(
        &self,
        buffer: &[u8],
        width: u32,
        height: u32,
        stride: u32,
    ) -> BackendResult<()> {
        let size = (stride as usize)
            .checked_mul(height as usize)
            .ok_or(LwsError::Failure)?;
        if width == 0 || height == 0 || buffer.len() < size {
            return Err(LwsError::InvalidArgument);
        }

        let mut event_queue = self.event_queue.borrow_mut();
        let mut state = self.state.borrow_mut();
        let queue = event_queue
            .as_mut()
            .ok_or(LwsError::PlatformNotInitialized)?;
        let qhandle = queue.handle();

        let shm = state.shm.clone().ok_or(LwsError::PlatformNotInitialized)?;
        let surface = state
            .surface
            .clone()
            .ok_or(LwsError::PlatformNotInitialized)?;

        let fd = create_shm_fd(size)?;
        let mut file = std::fs::File::from(fd);
        file.write_all(&buffer[..size])
            .map_err(|_| LwsError::Failure)?;

        let pool = shm.create_pool(file.as_fd(), size as i32, &qhandle, ());
        let wl_buffer = pool.create_buffer(
            0,
            width as i32,
            height as i32,
            stride as i32,
            wl_shm::Format::Argb8888,
            &qhandle,
            (),
        );
        pool.destroy();

        surface.attach(Some(&wl_buffer), 0, 0);
        surface.damage_buffer(0, 0, width as i32, height as i32);
        surface.commit();

        // shortcut: one retained buffer; a new frame replaces the previous one
        // without waiting for wl_buffer.release. Fine for a demo, upgrade to a
        // released-buffer pool for continuous animation.
        state.buffer = Some(wl_buffer);

        if let Some(conn) = self.connection.borrow().as_ref() {
            let _ = conn.flush();
        }
        Ok(())
    }

    fn create_popup(
        &self,
        parent_x: i32,
        parent_y: i32,
        width: i32,
        height: i32,
    ) -> BackendResult<()> {
        let mut event_queue = self.event_queue.borrow_mut();
        let mut state = self.state.borrow_mut();
        let queue = event_queue
            .as_mut()
            .ok_or(LwsError::PlatformNotInitialized)?;
        let qhandle = queue.handle();

        let compositor = state
            .compositor
            .as_ref()
            .cloned()
            .ok_or(LwsError::PlatformNotInitialized)?;
        let shell = state
            .shell
            .as_ref()
            .cloned()
            .ok_or(LwsError::PlatformNotInitialized)?;
        let parent_surface = state
            .surface
            .as_ref()
            .cloned()
            .ok_or(LwsError::PlatformNotInitialized)?;
        let parent_xdg_surface = state
            .xdg_surface
            .as_ref()
            .cloned()
            .ok_or(LwsError::PlatformNotInitialized)?;

        // Create a dedicated wl_surface for the popup.
        let popup_surface = compositor.create_surface(&qhandle, ());

        // Create an xdg_surface for the popup surface.
        let popup_xdg_surface = shell.get_xdg_surface(&popup_surface, &qhandle, ());

        // Create a positioner and set the popup geometry relative to the parent.
        let positioner = shell.create_positioner(&qhandle, ());
        positioner.set_size(width, height);
        positioner.set_anchor_rect(parent_x, parent_y, 1, 1);
        positioner.set_offset(0, 0);
        positioner.set_anchor(xdg_positioner::Anchor::TopLeft);
        positioner.set_gravity(xdg_positioner::Gravity::None);
        positioner.set_parent_size(state.width, state.height);

        // Assign the xdg_popup role to the popup surface, parented to the main surface.
        let xdg_popup =
            popup_xdg_surface.get_popup(Some(&parent_xdg_surface), &positioner, &qhandle, ());

        // Commit the popup surface so the compositor maps it.
        popup_surface.commit();

        state.popups.push(Popup {
            surface: popup_surface,
            xdg_surface: popup_xdg_surface,
            positioner,
            xdg_popup,
        });

        if let Some(conn) = self.connection.borrow().as_ref() {
            let _ = conn.flush();
        }
        Ok(())
    }
}

impl Drop for WindowBackendWayland {
    fn drop(&mut self) {
        self.destroy_window();
    }
}

fn create_shm_fd(size: usize) -> BackendResult<OwnedFd> {
    let name = b"lws-shm\0";
    let fd = unsafe {
        libc::memfd_create(
            name.as_ptr() as *const libc::c_char,
            libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING,
        )
    };
    if fd < 0 {
        return Err(LwsError::Failure);
    }
    let owned = unsafe { OwnedFd::from_raw_fd(fd) };
    let file = std::fs::File::from(owned);
    if file.set_len(size as u64).is_err() {
        return Err(LwsError::Failure);
    }
    Ok(OwnedFd::from(file))
}

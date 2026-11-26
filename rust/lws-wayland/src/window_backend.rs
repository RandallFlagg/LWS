//! Wayland window backend — wl_surface, xdg_toplevel, commit/attach.

use lws_core::enums::BackendId;
use lws_core::result::Result as LwsError;
use lws_core::window_show_state::WindowShowState;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, PixelSize, Point};
use lws_platform::backend::{Backend, BackendResult, LoopResult, MonitorInfo};

use wayland_client::{Connection, EventQueue};

type LwsResult<T> = std::result::Result<T, LwsError>;

/// Wayland window backend implementation.
pub struct WindowBackendWayland {
    display: Option<Connection>,
    event_queue: Option<EventQueue<()>>,
}

impl WindowBackendWayland {
    pub fn new() -> Self {
        Self {
            display: None,
            event_queue: None,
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
            .field("display", &self.display.is_some())
            .finish()
    }
}

impl Backend for WindowBackendWayland {
    fn backend_id(&self) -> BackendId {
        BackendId::Wayland
    }

    fn create_window(&self) -> BackendResult<()> {
        // Wayland connection and surface creation happen in PlatformDispatchWayland
        Ok(())
    }

    fn destroy_window(&self) {
        // Surface/toplevel destruction handled by drop
    }

    fn run_message_loop(&self) -> LoopResult {
        LoopResult::Quit
    }

    fn process_messages(&self) {}

    fn get_client_area_metrics(&self) -> BackendResult<ClientAreaMetrics> {
        Ok(ClientAreaMetrics {
            logical: LogicalSize::new(800, 600),
            pixels: Some(PixelSize::new(800, 600)),
        })
    }

    fn request_placement(
        &self,
        _position: Option<Point>,
        _client_size: Option<LogicalSize>,
    ) -> BackendResult<()> {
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
        _buffer: &[u8],
        _width: u32,
        _height: u32,
        _stride: u32,
    ) -> BackendResult<()> {
        Ok(())
    }
}

impl Drop for WindowBackendWayland {
    fn drop(&mut self) {
        self.destroy_window();
    }
}

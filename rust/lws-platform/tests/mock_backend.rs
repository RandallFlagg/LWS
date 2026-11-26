//! Mock backend for testing PlatformContext without a real display server.

#![allow(warnings)]

use std::cell::Cell;
use std::fmt::Debug;

use lws_core::enums::BackendId;
use lws_core::result::Result as LwsError;
use lws_core::window_show_state::WindowShowState;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, PixelSize, Point};
use lws_platform::backend::{Backend, BackendResult, LoopResult, MonitorInfo};

/// Mock backend that succeeds all operations without a real display.
#[derive(Debug)]
pub struct MockBackend {
    window_created: Cell<bool>,
    destroy_called: Cell<bool>,
}

impl MockBackend {
    pub fn new() -> Self {
        Self {
            window_created: Cell::new(false),
            destroy_called: Cell::new(false),
        }
    }

    pub fn window_created(&self) -> bool {
        self.window_created.get()
    }

    pub fn destroy_called(&self) -> bool {
        self.destroy_called.get()
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl Backend for MockBackend {
    fn backend_id(&self) -> BackendId {
        BackendId::Win32
    }

    fn create_window(&self) -> BackendResult<()> {
        self.window_created.set(true);
        Ok(())
    }

    fn destroy_window(&self) {
        self.destroy_called.set(true);
        self.window_created.set(false);
    }

    fn run_message_loop(&self) -> LoopResult {
        LoopResult::Continue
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
            name: "mock-0".to_string(),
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

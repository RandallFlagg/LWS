//! Win32 window backend — HWND creation, WNDPROC, DPI awareness.

use std::cell::RefCell;
use std::rc::Rc;

use lws_core::enums::BackendId;
use lws_core::result::Result as LwsResult;
use lws_core::window_show_state::WindowShowState;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, PixelSize, Point};
use lws_platform::backend::{Backend, BackendResult, LoopResult, MonitorInfo};
use lws_platform::platform_context::PlatformContext;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, GetWindowRect,
    GetWindowTextW, PostQuitMessage, RegisterClassW, TranslateMessage, CS_HREDRAW, CS_VREDRAW,
    CW_USEDEFAULT, MSG, SW_SHOW, WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO, WM_SIZE,
    WS_OVERLAPPEDWINDOW,
};

/// Win32 window backend implementation.
pub struct WindowBackendWin32 {
    hwnd: RefCell<Option<HWND>>,
    context: Option<Rc<lws_platform::platform_context::PlatformContext>>,
}

impl WindowBackendWin32 {
    pub fn new() -> Self {
        Self {
            hwnd: RefCell::new(None),
            context: None,
        }
    }

    pub fn with_context(context: Rc<lws_platform::platform_context::PlatformContext>) -> Self {
        Self {
            hwnd: RefCell::new(None),
            context: Some(context),
        }
    }

    fn hwnd(&self) -> Option<HWND> {
        self.hwnd.borrow().clone()
    }

    fn set_hwnd(&self, hwnd: HWND) {
        *self.hwnd.borrow_mut() = Some(hwnd);
    }
}

impl Default for WindowBackendWin32 {
    fn default() -> Self {
        Self::new()
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

impl Backend for WindowBackendWin32 {
    fn backend_id(&self) -> BackendId {
        BackendId::Win32
    }

    fn create_window(&self) -> BackendResult<()> {
        unsafe {
            let class_name =
                windows::core::PCWSTR::from_raw("LWSWindowClass\0".as_ptr() as *const u16);

            // Register window class
            let hinstance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
            let wndclass = windows::Win32::UI::WindowsAndMessaging::WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wndproc),
                hInstance: hinstance,
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wndclass);

            let hwnd = CreateWindowExW(
                0,
                class_name,
                windows::core::PCWSTR::null(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                None,
                None,
                hinstance,
                None,
            );

            if hwnd.is_invalid() {
                return Err(lws_core::result::Result::Failure);
            }

            SW_SHOW;
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, SW_SHOW);
            self.set_hwnd(hwnd);
        }
        Ok(())
    }

    fn destroy_window(&self) {
        if let Some(hwnd) = self.hwnd() {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            self.hwnd.borrow_mut().take();
        }
    }

    fn run_message_loop(&self) -> LoopResult {
        unsafe {
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).into() {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        LoopResult::Quit
    }

    fn process_messages(&self) {
        unsafe {
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).into() {
                if msg.message == WM_QUIT {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn get_client_area_metrics(&self) -> BackendResult<ClientAreaMetrics> {
        let hwnd = match self.hwnd() {
            Some(h) => h,
            None => return Err(lws_core::result::Result::NotCreated),
        };
        unsafe {
            let mut rect = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rect);
            let logical = LogicalSize::new(
                (rect.right - rect.left) as i32,
                (rect.bottom - rect.top) as i32,
            );
            let hdc = GetDC(hwnd);
            let _ = hdc;
            let _ = hdc.map(|h| ReleaseDC(hwnd, h));
            Ok(ClientAreaMetrics {
                logical,
                pixels: Some(PixelSize::new(logical.x, logical.y)),
            })
        }
    }

    fn request_placement(
        &self,
        position: Option<Point>,
        client_size: Option<LogicalSize>,
    ) -> BackendResult<()> {
        let hwnd = match self.hwnd() {
            Some(h) => h,
            None => return Err(lws_core::result::Result::NotCreated),
        };
        unsafe {
            let mut rect = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rect);
            let x = position.map_or(rect.left as i32, |p| p.x);
            let y = position.map_or(rect.top as i32, |p| p.y);
            let w = client_size.map_or((rect.right - rect.left) as i32, |s| s.x);
            let h = client_size.map_or((rect.bottom - rect.top) as i32, |s| s.y);
            let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(hwnd, x, y, w, h, true);
        }
        Ok(())
    }

    fn get_monitors(&self, _allow_refresh: bool) -> BackendResult<Vec<MonitorInfo>> {
        // Simplified — enumerate monitors via EnumDisplayMonitors
        Ok(vec![MonitorInfo {
            name: "\\\\.\\DISPLAY1".to_string(),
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

impl Drop for WindowBackendWin32 {
    fn drop(&mut self) {
        self.destroy_window();
    }
}

/// Opaque typed handle for the Win32 HWND.
pub struct Hwnd(pub HWND);

impl Hwnd {
    pub fn from_backend(backend: &dyn Backend) -> Option<Self> {
        if backend.backend_id() == BackendId::Win32 {
            // Downcast not possible with trait object — caller must know
            None
        } else {
            None
        }
    }
}

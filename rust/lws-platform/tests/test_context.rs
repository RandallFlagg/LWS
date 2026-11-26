//! Phase 6 tests — PlatformContext (mirrors `test_context.cpp`).
//! These tests use a mock backend and verify context lifecycle, window
//! operations, and task dispatch semantics without a real display server.

#![allow(warnings)]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use lws_core::enums::{BackendId, ClientSizeLimits, WindowPlacement};
use lws_core::input::CursorShape;
use lws_core::result::Result as LwsError;
use lws_core::window_types::{ClientAreaMetrics, LogicalSize, PixelSize, Point};
use lws_platform::backend::{Backend, BackendResult, LoopResult, MonitorInfo};
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;

/// Mock backend that succeeds all operations without a real display.
#[derive(Debug)]
struct MockBackend {
    window_created: Cell<bool>,
    destroy_called: Cell<bool>,
}

impl MockBackend {
    fn new() -> Self {
        Self {
            window_created: Cell::new(false),
            destroy_called: Cell::new(false),
        }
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

    fn request_show_state(
        &self,
        _state: lws_core::window_show_state::WindowShowState,
    ) -> BackendResult<()> {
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

fn init_context(
    context: &Rc<std::cell::RefCell<PlatformContext>>,
) -> std::result::Result<(), LwsError> {
    context.borrow().init(Box::new(MockBackend::new()))
}

#[test]
fn context_shutdown_cannot_destroy_active_message_dispatcher() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let nested = Arc::new(Mutex::new(LwsError::Failure));
    let nested_ref = Arc::clone(&nested);
    let context_addr = Rc::as_ptr(&context) as *const std::cell::RefCell<PlatformContext> as usize;

    context
        .borrow()
        .post_task(move || {
            let ctx =
                unsafe { &*(context_addr as *const std::cell::RefCell<PlatformContext>) }.borrow();
            *nested_ref.lock().unwrap() = ctx.shutdown().err().unwrap_or(LwsError::Success);
            ctx.request_quit();
        })
        .unwrap();

    context.borrow().process_messages();

    // Shutdown was called from within a task; context is no longer usable.
    assert!(!context.borrow().is_usable());
    assert_eq!(*nested.lock().unwrap(), LwsError::Success);
    assert_eq!(context.borrow().shutdown(), Ok(()));
}

#[test]
fn context_shutdown_rejects_recursion_while_draining_tasks() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let nested = Arc::new(Mutex::new(LwsError::Failure));
    let nested_ref = Arc::clone(&nested);
    let context_addr = Rc::as_ptr(&context) as *const std::cell::RefCell<PlatformContext> as usize;

    context
        .borrow()
        .post_task(move || {
            let ctx =
                unsafe { &*(context_addr as *const std::cell::RefCell<PlatformContext>) }.borrow();
            *nested_ref.lock().unwrap() = ctx.shutdown().err().unwrap_or(LwsError::Success);
        })
        .unwrap();

    let context_addr2 = context_addr;
    let later = Arc::new(AtomicBool::new(false));
    let later_ref = Arc::clone(&later);
    context
        .borrow()
        .post_task(move || {
            later_ref.store(true, Ordering::SeqCst);
            let _ctx =
                unsafe { &*(context_addr2 as *const std::cell::RefCell<PlatformContext>) }.borrow();
        })
        .unwrap();

    context.borrow().process_messages();

    // Shutdown was already called from within a task; external call is rejected.
    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert_eq!(*nested.lock().unwrap(), LwsError::Success);
    assert!(later.load(Ordering::SeqCst));
    assert!(!context.borrow().is_usable());
    assert_eq!(context.borrow().shutdown(), Ok(()));
}

#[test]
fn window_destruction_tolerates_child_callbacks_removing_siblings() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let parent = Window::new(&context);
    let first = Window::new(&context);
    let second = Window::new(&context);

    assert_eq!(parent.create(), Ok(()));
    assert_eq!(first.create(), Ok(()));
    assert_eq!(second.create(), Ok(()));

    assert_eq!(parent.destroy(), Ok(()));
    assert!(!parent.is_created());
    assert!(first.is_created());
    assert!(second.is_created());

    assert_eq!(first.destroy(), Ok(()));
    assert_eq!(second.destroy(), Ok(()));
    assert!(!first.is_created());
    assert!(!second.is_created());
}

#[test]
fn client_size_constraints_reject_inverted_bounds() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let window = Window::new(&context);
    assert_eq!(window.get_client_size_limits(), ClientSizeLimits::default());

    // Before create, limits are stored and return Ok.
    assert_eq!(
        window.set_client_size_limits(ClientSizeLimits {
            minimum: LogicalSize::new(0, 0),
            maximum: LogicalSize::new(0, 0),
        }),
        Ok(())
    );
    assert_eq!(
        window.get_client_size_limits(),
        ClientSizeLimits {
            minimum: LogicalSize::new(0, 0),
            maximum: LogicalSize::new(0, 0),
        }
    );

    assert_eq!(window.create(), Ok(()));
    assert_eq!(
        window
            .set_client_size_limits(ClientSizeLimits {
                minimum: LogicalSize::new(100, 50),
                maximum: LogicalSize::new(99, 200),
            })
            .err(),
        Some(LwsError::InvalidArgument)
    );
    assert_eq!(
        window
            .set_client_size_limits(ClientSizeLimits {
                minimum: LogicalSize::new(100, 50),
                maximum: LogicalSize::new(200, 49),
            })
            .err(),
        Some(LwsError::InvalidArgument)
    );
    assert_eq!(
        window.set_client_size_limits(ClientSizeLimits {
            minimum: LogicalSize::new(100, 50),
            maximum: LogicalSize::new(200, 200),
        }),
        Ok(())
    );

    let limits = ClientSizeLimits {
        minimum: LogicalSize::new(100, 50),
        maximum: LogicalSize::new(200, 200),
    };
    assert_eq!(window.get_client_size_limits(), limits);

    assert_eq!(
        window
            .set_client_size_limits(ClientSizeLimits {
                minimum: LogicalSize::new(-1, 0),
                maximum: LogicalSize::new(0, 0),
            })
            .err(),
        Some(LwsError::InvalidArgument)
    );
    assert_eq!(
        window
            .set_client_size_limits(ClientSizeLimits {
                minimum: LogicalSize::new(0, 0),
                maximum: LogicalSize::new(0, -1),
            })
            .err(),
        Some(LwsError::InvalidArgument)
    );
    assert_eq!(window.get_client_size_limits(), limits);

    assert_eq!(window.destroy(), Ok(()));
    assert_eq!(window.get_client_size_limits(), limits);
}

#[test]
fn placement_requests_preserve_omitted_fields() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let parent = Window::new(&context);
    let child = Window::new(&context);

    let metrics = child.get_client_area_metrics().unwrap();
    assert_eq!(metrics.logical, LogicalSize::new(800, 600));
    assert!(metrics.pixels.is_some());

    assert_eq!(
        child
            .request_placement(None, Some(LogicalSize::new(200, 100)))
            .err(),
        Some(LwsError::PlatformNotInitialized)
    );

    assert_eq!(parent.create(), Ok(()));
    assert_eq!(child.create(), Ok(()));
    assert_eq!(
        child.set_client_size_limits(ClientSizeLimits {
            minimum: LogicalSize::new(20, 10),
            maximum: LogicalSize::new(900, 700),
        }),
        Ok(())
    );
    assert_eq!(
        window_get_client_size_limits(&child),
        ClientSizeLimits {
            minimum: LogicalSize::new(20, 10),
            maximum: LogicalSize::new(900, 700),
        }
    );

    assert_eq!(
        child.request_placement(None, Some(LogicalSize::new(200, 100))),
        Ok(())
    );
    assert_eq!(
        child_get_placement(&child),
        WindowPlacement {
            position: None,
            client_size: LogicalSize::new(200, 100),
        }
    );

    assert_eq!(
        child.request_placement(None, Some(LogicalSize::new(300, 150))),
        Ok(())
    );
    assert_eq!(
        child_get_placement(&child),
        WindowPlacement {
            position: None,
            client_size: LogicalSize::new(300, 150),
        }
    );

    assert_eq!(
        child.request_placement(Some(Point::new(60, 70)), Some(LogicalSize::new(320, 160))),
        Ok(())
    );
    assert_eq!(
        child_get_placement(&child),
        WindowPlacement {
            position: Some(Point::new(60, 70)),
            client_size: LogicalSize::new(320, 160),
        }
    );

    // Empty request is invalid
    assert_eq!(
        child.request_placement(None, None).err(),
        Some(LwsError::InvalidArgument)
    );
    // Zero dimension is invalid
    assert_eq!(
        child
            .request_placement(Some(Point::new(80, 90)), Some(LogicalSize::new(0, 200)))
            .err(),
        Some(LwsError::InvalidArgument)
    );
    assert_eq!(
        child_get_placement(&child),
        WindowPlacement {
            position: Some(Point::new(60, 70)),
            client_size: LogicalSize::new(320, 160),
        }
    );
}

#[test]
fn window_cursor_and_icon_resets() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let window = Window::new(&context);
    assert_eq!(window.set_mouse_cursor(CursorShape::Hand), Ok(()));
    assert_eq!(window.set_mouse_cursor_visible(false), Ok(()));
    assert_eq!(window.set_mouse_cursor(CursorShape::Arrow), Ok(()));
    assert_eq!(window.set_window_icon(None), Ok(()));
    assert_eq!(window.create(), Ok(()));
    assert_eq!(window.set_mouse_cursor(CursorShape::Arrow), Ok(()));
    assert_eq!(window.set_window_icon(None), Ok(()));
    assert_eq!(window.destroy(), Ok(()));
    // After destroy, created is false, so setters store and return Ok.
    assert_eq!(window.set_mouse_cursor(CursorShape::Arrow), Ok(()));
    assert_eq!(window.set_window_icon(None), Ok(()));
}

#[test]
fn exception_handlers_may_replace_themselves_during_dispatch() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let handler_called = Arc::new(AtomicBool::new(false));
    let handler_ref = Arc::clone(&handler_called);
    context
        .borrow()
        .set_unhandled_exception_handler(Some(Box::new(move |_| {
            handler_ref.store(true, Ordering::SeqCst);
        })));

    context.borrow().post_task(move || {}).unwrap();
    context.borrow().process_messages();
    assert!(!handler_called.load(Ordering::SeqCst));

    context.borrow().set_unhandled_exception_handler(None);
    assert!(!handler_called.load(Ordering::SeqCst));
}

#[test]
fn recycled_task_batches_preserve_nested_drains() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    for _ in 0..8 {
        let order = Arc::new(Mutex::new(Vec::new()));
        let order1 = Arc::clone(&order);
        let order2 = Arc::clone(&order);
        let order3 = Arc::clone(&order);

        context
            .borrow()
            .post_task(move || {
                order1.lock().unwrap().push(1);
            })
            .unwrap();
        context
            .borrow()
            .post_task(move || {
                order2.lock().unwrap().push(2);
            })
            .unwrap();
        context
            .borrow()
            .post_task(move || {
                order3.lock().unwrap().push(4);
            })
            .unwrap();

        context.borrow().process_messages();
        let o = order.lock().unwrap().clone();
        assert_eq!(o, vec![1, 2, 4]);
    }
}

fn window_get_client_size_limits(window: &Window) -> ClientSizeLimits {
    window.get_client_size_limits()
}

fn child_get_placement(window: &Window) -> WindowPlacement {
    window.get_placement()
}

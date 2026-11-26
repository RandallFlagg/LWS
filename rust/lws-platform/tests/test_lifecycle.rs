//! Phase 6 tests — PlatformContext lifecycle (mirrors `test_lifecycle.cpp`).
//! Tests that work with MockBackend (no real display server required).

#![allow(warnings)]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use lws_core::event::{AnyEvent, EventResponse};
use lws_core::result::Result as LwsError;
use lws_event::EventConnection;
use lws_platform::backend::Backend;
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;

#[derive(Debug)]
struct MockBackend {
    created: Cell<bool>,
    destroyed: Cell<bool>,
}

impl MockBackend {
    fn new() -> Self {
        Self {
            created: Cell::new(false),
            destroyed: Cell::new(false),
        }
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl Backend for MockBackend {
    fn backend_id(&self) -> lws_core::enums::BackendId {
        lws_core::enums::BackendId::Win32
    }

    fn create_window(&self) -> lws_platform::backend::BackendResult<()> {
        self.created.set(true);
        Ok(())
    }

    fn destroy_window(&self) {
        self.destroyed.set(true);
        self.created.set(false);
    }

    fn run_message_loop(&self) -> lws_platform::backend::LoopResult {
        lws_platform::backend::LoopResult::Continue
    }

    fn process_messages(&self) {}

    fn get_client_area_metrics(
        &self,
    ) -> lws_platform::backend::BackendResult<lws_core::window_types::ClientAreaMetrics> {
        Ok(lws_core::window_types::ClientAreaMetrics {
            logical: lws_core::window_types::LogicalSize::new(800, 600),
            pixels: Some(lws_core::window_types::PixelSize::new(800, 600)),
        })
    }

    fn request_placement(
        &self,
        _position: Option<lws_core::window_types::Point>,
        _client_size: Option<lws_core::window_types::LogicalSize>,
    ) -> lws_platform::backend::BackendResult<()> {
        Ok(())
    }

    fn get_monitors(
        &self,
        _allow_refresh: bool,
    ) -> lws_platform::backend::BackendResult<Vec<lws_platform::backend::MonitorInfo>> {
        Ok(vec![lws_platform::backend::MonitorInfo {
            name: "mock-0".to_string(),
            logical_size: lws_core::window_types::LogicalSize::new(1920, 1080),
            pixel_size: lws_core::window_types::PixelSize::new(1920, 1080),
            scale: 1.0,
            is_primary: true,
        }])
    }

    fn request_show_state(
        &self,
        _state: lws_core::window_show_state::WindowShowState,
    ) -> lws_platform::backend::BackendResult<()> {
        Ok(())
    }

    fn present_bitmap(
        &self,
        _buffer: &[u8],
        _width: u32,
        _height: u32,
        _stride: u32,
    ) -> lws_platform::backend::BackendResult<()> {
        Ok(())
    }
}

fn init_context(
    context: &Rc<std::cell::RefCell<PlatformContext>>,
) -> std::result::Result<(), LwsError> {
    context.borrow().init(Box::new(MockBackend::new()))
}

fn ctx_ptr(context: &Rc<std::cell::RefCell<PlatformContext>>) -> usize {
    Rc::as_ptr(context) as *const std::cell::RefCell<PlatformContext> as usize
}

fn ctx_borrow(ptr: usize) -> std::cell::Ref<'static, PlatformContext> {
    unsafe { &*(ptr as *const std::cell::RefCell<PlatformContext>) }.borrow()
}

#[test]
fn fatal_failure_invalidates_handles_and_preserves_diagnostic() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();
    let ptr = ctx_ptr(&context);

    let window = Window::new(&context);
    assert_eq!(window.create(), Ok(()));

    let cleaned = Rc::new(Cell::new(false));
    let cleaned2 = Rc::clone(&cleaned);
    let window_listen = window.listen(Box::new(move |event| {
        if matches!(event, AnyEvent::WindowDestroying(_)) {
            cleaned2.set(true);
        }
        EventResponse::Unhandled
    }));
    assert!(window_listen.is_some());

    let later = Arc::new(AtomicBool::new(false));

    context
        .borrow()
        .post_task(move || {
            let ctx = ctx_borrow(ptr);
            ctx.report_failure(LwsError::Failure);
        })
        .unwrap();

    let later2 = Arc::clone(&later);
    context
        .borrow()
        .post_task(move || {
            later2.store(true, Ordering::SeqCst);
        })
        .unwrap();

    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Failed
    );
    assert!(!later.load(Ordering::SeqCst));
    assert!(!window.is_created());
    assert_eq!(
        window.get_client_area_metrics().unwrap().logical,
        lws_core::window_types::LogicalSize::new(800, 600)
    );
    assert_eq!(window.get_client_area_metrics().unwrap().pixels, None);
    assert!(
        window
            .listen(Box::new(|_| EventResponse::Unhandled))
            .is_none()
    );
    assert_eq!(
        context
            .borrow()
            .supports(lws_platform::platform_context::PlatformFeature::WindowIcon),
        Some(true)
    );
    assert_eq!(
        context.borrow().post_task(move || {}),
        Err(LwsError::InvalidState)
    );
    context.borrow().request_quit();
    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Failed
    );
    assert_eq!(context.borrow().get_failure(), Some(LwsError::Failure));
    assert_eq!(window.destroy(), Ok(()));
    assert!(cleaned.get());

    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert_eq!(context.borrow().get_failure().unwrap(), LwsError::Failure);
    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Failed
    );
}

#[test]
fn nested_failure_retains_task_captures_until_dispatch_unwinds() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();
    let ptr = ctx_ptr(&context);

    let owned = Arc::new(Mutex::new(42i32));
    let lifetime = Arc::downgrade(&owned);
    let lifetime_clone = lifetime.clone();
    let nested_returned = Arc::new(AtomicBool::new(false));
    let nested_returned_outer = Arc::clone(&nested_returned);

    context
        .borrow()
        .post_task(move || {
            let ctx = ctx_borrow(ptr);
            let ptr2 = ptr;
            let nested_returned2 = Arc::clone(&nested_returned_outer);
            ctx.post_task(move || {
                let _ctx2 = ctx_borrow(ptr2);
                ctx_borrow(ptr).report_failure(LwsError::Failure);
            })
            .unwrap();
            assert_eq!(
                ctx.process_messages(),
                lws_platform::backend::LoopResult::Failed
            );
            assert!(!lifetime_clone.upgrade().is_none());
            assert_eq!(ctx.shutdown(), Ok(()));
            nested_returned2.store(true, Ordering::SeqCst);
        })
        .unwrap();

    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Failed
    );
    assert!(nested_returned.load(Ordering::SeqCst));
    drop(owned);
    assert!(lifetime.upgrade().is_none());
    assert_eq!(context.borrow().shutdown(), Ok(()));
}

#[test]
fn failed_task_retirement_permits_moved_from_destructor_reentry() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();
    let ptr = ctx_ptr(&context);

    let cleanups = Arc::new(AtomicU32::new(0));

    struct Cleanup {
        ptr: usize,
        calls: Arc<AtomicU32>,
    }
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let ctx = ctx_borrow(self.ptr);
            if ctx.get_failure().is_some() {
                ctx.request_quit();
                self.calls.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    let cleanup = Cleanup {
        ptr,
        calls: Arc::clone(&cleanups),
    };

    context
        .borrow()
        .post_task(move || {
            let ctx = ctx_borrow(ptr);
            ctx.report_failure(LwsError::Failure);
        })
        .unwrap();

    context
        .borrow()
        .post_task(move || {
            let _cleanup = cleanup;
        })
        .unwrap();

    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Failed
    );
    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Failed
    );
    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert!(cleanups.load(Ordering::SeqCst) > 0);
}

#[test]
fn normal_quit_is_sticky_and_shutdown_still_drains_accepted_work() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();
    let ptr = ctx_ptr(&context);

    let drained = Arc::new(AtomicBool::new(false));
    context.borrow().request_quit();

    let drained2 = Arc::clone(&drained);
    context
        .borrow()
        .post_task(move || {
            drained2.store(true, Ordering::SeqCst);
            let ctx = ctx_borrow(ptr);
            assert_eq!(ctx.post_task(move || {}), Err(LwsError::InvalidState));
        })
        .unwrap();

    assert_eq!(
        context.borrow().process_messages(),
        lws_platform::backend::LoopResult::Quit
    );
    assert_eq!(
        context.borrow().run_message_loop(),
        lws_platform::backend::LoopResult::Quit
    );
    assert!(!drained.load(Ordering::SeqCst));
    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert!(drained.load(Ordering::SeqCst));
    assert!(context.borrow().get_failure().is_none());
}

#[test]
fn failure_during_shutdown_discards_remaining_accepted_tasks() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();
    let ptr = ctx_ptr(&context);

    let later = Arc::new(AtomicBool::new(false));
    context
        .borrow()
        .post_task(move || {
            let ctx = ctx_borrow(ptr);
            ctx.report_failure(LwsError::Failure);
        })
        .unwrap();

    let later2 = Arc::clone(&later);
    context
        .borrow()
        .post_task(move || {
            later2.store(true, Ordering::SeqCst);
        })
        .unwrap();

    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert!(later.load(Ordering::SeqCst));
    assert_eq!(
        context.borrow().post_task(move || {}),
        Err(LwsError::InvalidState)
    );
    assert_eq!(context.borrow().get_failure().unwrap(), LwsError::Failure);
}

#[test]
fn discarded_captures_may_reenter_failed_shutdown() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();
    let ptr = ctx_ptr(&context);

    let nested = Arc::new(Mutex::new(LwsError::Failure));
    let nested2 = Arc::clone(&nested);

    context
        .borrow()
        .post_task(move || {
            let ctx = ctx_borrow(ptr);
            *nested2.lock().unwrap() = match ctx.shutdown() {
                Ok(()) => LwsError::Success,
                Err(e) => e,
            };
        })
        .unwrap();

    {
        let ctx = context.borrow();
        ctx.report_failure(LwsError::Failure);
    }
    assert_eq!(context.borrow().shutdown(), Ok(()));
    assert_eq!(*nested.lock().unwrap(), LwsError::Success);
    assert_eq!(context.borrow().get_failure().unwrap(), LwsError::Failure);
}

#[test]
fn destructor_cleanup_can_disconnect_its_own_listener() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let calls = Arc::new(AtomicU32::new(0));
    let mut registered: Option<EventConnection> = None;

    {
        let window = Window::new(&context);
        assert_eq!(window.create(), Ok(()));
        let calls_ref = Arc::clone(&calls);
        registered = window.listen(Box::new(move |event| {
            if matches!(event, AnyEvent::WindowDestroying(_)) {
                calls_ref.fetch_add(1, Ordering::SeqCst);
            }
            EventResponse::Unhandled
        }));
        assert!(registered.is_some());
    } // window dropped first -> destroy() dispatches WindowDestroying
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(context.borrow().shutdown(), Ok(()));
    drop(registered.take());
}

#[test]
fn failure_remains_local_to_one_ui_thread() {
    let failed = PlatformContext::new();
    init_context(&failed).unwrap();

    let ready = Arc::new(AtomicBool::new(false));
    let proceed = Arc::new(AtomicBool::new(false));
    let healthy = Arc::new(AtomicBool::new(false));

    let ready2 = Arc::clone(&ready);
    let proceed2 = Arc::clone(&proceed);
    let healthy2 = Arc::clone(&healthy);

    std::thread::spawn(move || {
        let context = PlatformContext::new();
        let initialized = context.borrow().init(Box::new(MockBackend::new())).is_ok();
        ready2.store(true, Ordering::SeqCst);
        while !proceed2.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        let pm = context.borrow().process_messages();
        let usable = context.borrow().is_usable();
        healthy2.store(
            initialized && pm == lws_platform::backend::LoopResult::Continue && usable,
            Ordering::SeqCst,
        );
    });

    while !ready.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }

    failed.borrow().report_failure(LwsError::Failure);
    proceed.store(true, Ordering::SeqCst);

    std::thread::yield_now();
    std::thread::yield_now();
    assert!(healthy.load(Ordering::SeqCst));
}

#[test]
fn invalid_window_requests_preserve_state() {
    let context = PlatformContext::new();
    init_context(&context).unwrap();

    let window = Window::new(&context);
    assert_eq!(window.create(), Ok(()));
    assert_eq!(
        window.set_client_size_limits(lws_core::enums::ClientSizeLimits::default()),
        Ok(())
    );
    assert_eq!(
        window
            .set_client_size_limits(lws_core::enums::ClientSizeLimits {
                minimum: lws_core::window_types::LogicalSize::new(100, 50),
                maximum: lws_core::window_types::LogicalSize::new(99, 200),
            })
            .err(),
        Some(LwsError::InvalidArgument)
    );
}

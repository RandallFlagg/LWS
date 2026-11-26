# LWS C++26 → Rust Migration Plan (TDD)

**Goal**: Migrate LWS from C++26 to Rust as a test-driven conversion. The C++ CMake build stays active in parallel; Rust is built alongside it and gradually replaces functionality. LLUtils is not ported — its public-header types are replaced with Rust equivalents.

**Core principle**: Keep the observable behavior specified by the existing ~17k lines of Catch2 tests (the behavioral contract). Redesign internals idiomatically for Rust's ownership model — do not replicate `shared_ptr`/`weak_ptr`, `std::variant`, `std::function`, templates, RAII destructors, or exceptions line-for-line.

---

## Repo layout (target)

```
LWS/
├── CMakeLists.txt          # existing C++ build (stays active)
├── src/                    # existing C++ sources (untouched during migration)
├── tests/                  # existing Catch2 tests (untouched during migration)
├── rust/                   # new Cargo workspace
│   ├── Cargo.toml          # workspace root
│   ├── lws-core/           # pure Rust types (no backend)          → Phase 1
│   ├── lws-event/          # listener system                       → Phase 2
│   ├── lws-platform/       # PlatformContext, backend abstraction    → Phase 3
│   ├── lws-win32/          # Win32 backend (windows crate FFI)     → Phase 4
│   ├── lws-wayland/        # Wayland backend (wayland-client)      → Phase 4
│   ├── lws-ui/             # controls, layout, grid                → Phase 5
│   ├── tests/              # Rust test suites mirroring C++ tests  → all phases
│   └── Cargo.lock
├── .kilo/plans/MIGRATION.md   # this file
```

Each Rust crate maps to a C++ subsystem. Tests live in `rust/tests/` and mirror the C++ test file names where meaningful.

---

## Phase 0 — Setup & foundation

**Objective**: Create the Rust workspace with a compileable empty crate and a CI check that both C++ and Rust builds succeed in parallel.

**Tasks**:
1. Create a new git branch (e.g. `rust-migration` or `rust-initial`) from the current default branch.
2. Create `rust/Cargo.toml` workspace root with members for all crates (initially empty/stub).
3. Add `rust/lws-core/` with `Cargo.toml` and `src/lib.rs` compiling as `no_std`-friendly where possible (standard library OK for now).
4. Add a CI/script check: `cmake --build build` (C++) AND `cargo build --workspace` (Rust) both pass.
5. Document the Rust edition (2024) and MSRV in `rust/Cargo.toml`.
6. Add `.gitignore` entries for `rust/target/`.
7. Commit all new files with message `"rust: initial migration scaffold"` (do not commit C++ changes).

**Definition of done**: `cargo build --workspace` compiles zero crates successfully; C++ build unchanged; branch and initial commit exist.

**Risks**: None (additive only).

---

## Phase 1 — Pure types (LLUtils replacement)

**Objective**: Replace every LLUtils public-header type LWS depends on with Rust equivalents. No backend, no windowing, no events — just data types.

**LLUtils types to replace** (confirmed usage in LWS public headers/sources):

| LLUtils header | LWS usage | Rust replacement |
|---|---|---|
| `Point.h` | `WindowTypes.hpp` | `pub struct Point { x: i32, y: i32 }` |
| `Rect.h` | `WindowTypes.hpp` | `pub struct Rect { origin: Point, size: LogicalSize }` |
| `Color.h` | `Bitmap.hpp`, `WindowTypes.hpp` | `pub struct Color { r: u8, g: u8, b: u8, a: u8 }` |
| `Buffer.h` | `Clipboard.hpp` (`ClipboardDataView`) | `pub struct Buffer { data: Vec<u8> }` |
| `BitFlags.h` + `EnumClassBitwise.h` | `WindowTypes.hpp` (WindowStyle, etc.) | Rust `bitflags` crate or manual `#[repr(u32)]` enum + operators |
| `StringDefs.h` | `StringDefs.hpp`, example.cpp | `pub const` string literals |
| `UniqueIDProvider.h` | `NotificationIconGroup.cpp` (transitive) | `AtomicU64` counter |
| `Exception.h` | multiple `.cpp` | `Result<T, LwsError>` (no exceptions in Rust) |

**TDD tests** (mirror `test_unit.cpp`):
- `Result` enum: all discriminant values match C++ (`Success=0`, `Failure`, `InvalidArgument`, `InvalidState`, `NotSupported`, `AlreadyCreated`, `NotCreated`, `PlatformNotInitialized`, `IncompatibleThreadApartment`)
- `WindowConfig` defaults: `clientSize = (800, 600)`, `visible=false`, `eraseBackground=true`, `alwaysOnTop=false`, `transparent=false`, min/max limits = 0
- `LogicalSize` / `PixelSize` are non-convertible (separate types, no `From`/`Into` impl between them)
- `KeyCode`, `MouseButton`, `CursorShape` enum values
- `BitmapBuffer`, `WindowIcon`, `Cursor` constructors
- `ClientAreaMetrics::Scale()` computes `pixels / logical`, returns `None` if pixels absent or logical dimension is zero
- `ContentScale` per-axis scale

**Definition of done**: `rust/tests/test_types.rs` passes; `lws-core` compiles with no LLUtils dependency; every `test_unit.cpp` concept has a Rust equivalent.

**Risks**: `bitflags` crate decision — prefer manual impl to avoid external dependency; revisit if ergonomics suffer.

---

## Phase 2 — Listener/event system

**Objective**: Reimplement LWS's listener dispatch semantics idiomatically in Rust. This is the hardest part of the migration.

**Key insight from codebase**: LWS does NOT use `LLUtils::Event` for its core listener system. `ListenerState` (`src/LWS/source/internal/ListenerState.hpp`) is LWS's own ~247-line implementation with:
- `shared_ptr`-based registration list
- Pending-list mutation during dispatch (new registrations queued, published after outermost dispatch)
- Dispatch-depth tracking (nested dispatch sees active list)
- `Close()` marks all listeners disconnected, flushes after outermost dispatch returns
- Retired-capture capture release after list edit
- `EventConnection` with `weak_ptr` → `ListenerState`, thread-affine (`std::thread::id`)

`LLUtils::Event` is used directly only in `NotificationIconGroup` (one `RaiseWhile` call pattern) and `test_lifecycle.cpp`.

**TDD tests** (mirror `test_listener_mutation.cpp`):
1. "Nested dispatch shares one pending list until the outermost event returns" — registration during dispatch goes to pending list; not visible during current dispatch; published on next dispatch.
2. "Pending registrations can disconnect and cannot reappear after Close" — mid-dispatch Remove then Close; disconnected listener never runs; new registrations after Close don't appear.
3. "Handled and exceptional returns publish pending registrations" — `Handled` response stops ordinary dispatch but pending list still publishes; panic caught by handler increments error counter; pending listener runs on next dispatch.
4. "Retired captures can register and dispatch without invalidating publication" — capture destructor runs during cleanup, registers new listener, dispatches nested event; publication unaffected.
5. Win32: "Portable and typed events share the deferred publication boundary" — platform listener added during portable dispatch is not visible during nested platform dispatch; visible on next platform dispatch.
6. "New cleanup listeners and timer targets receive nested destruction" — end-to-end with Window + Timer + backend.
7. "Bulk close releases callbacks after detaching both listener lists" — 100 listeners, first dispatch closes all; all captures released; `IsClosed()` true.

**Rust design decisions** (to be finalized in Phase 2 implementation):
- `Arc<Mutex<Vec<Weak<Listener>>>>` or slotmap (`generational-arena`-style) for registration storage — avoids `shared_ptr`/`weak_ptr` clone soup
- `Vec<Box<dyn FnMut(AnyEvent) -> EventResponse>>` or trait-object callbacks instead of `std::function`
- Thread affinity: store `std::thread::id` equivalent; assert on `Disconnect()`/`IsConnected()`
- `AnyEvent` = Rust `enum` (not `std::variant`) with all 19 event types
- `EventConnection` = handle with `Weak<ListenerState>` + listener ID + thread ID
- No exceptions: panics in callbacks caught with `std::panic::catch_unwind`, reported via `ReportUnhandledException` equivalent

**Definition of done**: `rust/tests/test_listener.rs` passes all 7 scenarios; `lws-event` crate compiles; no `shared_ptr`/`weak_ptr` semantics replicated — Rust ownership model used throughout.

**Risks**: Mid-dispatch mutation with `RefCell`/`Mutex` can deadlock if callbacks reenter. Must test reentrancy scenarios explicitly. Consider a "pending list swap" approach mirroring C++ but with `Arc` swap instead of `shared_ptr` copy.

---

## Phase 3 — PlatformContext & core abstraction

**Objective**: Port `PlatformContext`, `Window` handle, `Result`-based API, thread affinity, task queue, failure handling.

**TDD tests** (mirror `test_context.cpp`):
- Context init succeeds with Win32/Wayland backend (or returns `NotSupported`/error on unsupported platform)
- `GetAvailableBackends()` reports compiled backends
- `Supports()` queries optional behavior without global state
- `IsCurrentThread()` returns true on context thread, false elsewhere
- `PostTask()` runs task on context thread
- `RequestQuit()` sets sticky quit state
- `RunMessageLoop()` returns `LoopResult::Quit` after `RequestQuit()`
- `GetFailure()` returns first backend diagnostic; retained through `Shutdown()`
- Failed context init may retry; successful shutdown is terminal
- `Shutdown()` rejects active dispatch or bound objects; drains accepted tasks; new posts during drain rejected

**TDD tests** (mirror `test_lifecycle.cpp`):
- `Window` permanently borrows active context; at most one successful native lifetime
- `Create()` succeeds once; retryable after failure
- `Destroy()` runs from callbacks; executing C++ Window must survive active dispatch
- Owned/modal window families: owner destroys → owned family destroyed
- Modal dialog disables owner; hiding restores owner
- `EventWindowDestroying{false}` when backend already lost
- Recursive destruction of destroying window returns `InvalidState`
- `GetClientAreaMetrics()` returns logical + optional pixels
- `RequestPlacement()` with optional position/size; omitted fields unchanged
- `GetMonitors(allowRefresh=true)` returns fresh snapshot
- `RequestShowState(Maximized)` from fullscreen
- `PresentBitmap()` borrows caller pixels for call duration only

**Rust design**:
- `PlatformContext` owns backend, UI thread, task queue, message loop — single ownership, no `shared_ptr`
- `Window` borrows context via `&PlatformContext` or a context handle; `Window` is not `Clone`, not `Copy`
- `Result<T, LwsError>` everywhere instead of C++ `std::expected<T, Result>` + exceptions
- Task queue: `crossbeam-channel` or `std::sync::mpsc` (unbounded, matching C++ "queue is unbounded")
- Thread affinity: `std::thread::id` stored at init; `IsCurrentThread()` compares
- Failure: `Option<LwsError>` stored on context; `GetFailure()` returns reference

**Definition of done**: `rust/tests/test_context.rs` and `rust/tests/test_lifecycle.rs` pass; `lws-platform` crate compiles; Window lifecycle matches C++ test scenarios.

**Risks**: Borrow checker will resist `Window` borrowing `PlatformContext` mutably while context needs to dispatch events to window listeners. Likely need interior mutability (`Mutex`/`RwLock` on listener state) or split context into immutable config + mutable state behind a handle.

---

## Phase 4 — Native backends (Win32 & Wayland)

**Objective**: Port Win32 and Wayland backend implementations using FFI.

**Win32** (via `windows` crate):
- `BootstrapProcess()`, `Init(BackendId::Win32)`
- `WindowBackendWin32`: HWND creation, WNDPROC, DPI awareness, message loop (`RunMessageLoop`/`ProcessMessages`)
- `PlatformDispatchWin32`: message pumping, timer dispatch, DPI change handling
- `CursorBackendWin32`, `ClipboardWin32`, `FileDialogWin32`, `TextClipboardWin32`
- `WindowExtensionsWin32`: `GetHwnd`, `GetDpi`, platform event listener (`PlatformCallback` → `Option<LRESULT>`)
- `NotificationIconGroupWin32`
- `DragAndDropTargetWin32`, `MonitorInfoWin32`

**Wayland** (via `wayland-client` + `wayland-scanner` generated code):
- `WindowBackendWayland`: wl_surface, xdg_toplevel, commit/attach
- `PlatformDispatchWayland`: event queue dispatch (wl_display_dispatch), timerfd in wait loop
- `CursorBackendWayland`, `ClipboardWayland`, `TextClipboardWayland`
- `CaptionRendererWayland` (pangocairo via FFI)
- Protocols: xdg-shell, xdg-decoration, relative-pointer, pointer-constraints, fractional-scale-v1, viewporter, xdg-toplevel-icon-v1
- Private compositor server for tests (wayland-server)

**TDD tests** (mirror `test_win32.cpp`, `test_wayland.cpp`, `test_wayland_protocol.cpp`):
- HWND/surface creation and destruction
- DPI normalization (Win32 logical units at 96 DPI)
- Wayland scale: `ceil(logical * preferredScale)`, buffer scale 1, viewport destination = logical size
- Timerfd arm/disarm in context wait loop
- Clipboard transfer waiting on pipe readiness
- Portal dialog nested timed D-Bus pump (Wayland)
- Private protocol server: deterministic seat capability/removal/promotion, cursor focus/serial, integer/fractional scale

**Definition of done**: `rust/tests/test_win32.rs` and `rust/tests/test_wayland.rs` pass on respective platforms; backends compile behind feature flags (`win32`, `wayland`); C++ and Rust backends produce identical observable behavior for shared tests.

**Risks**: `windows` crate is large; consider feature-gating to only needed Win32 modules. Wayland protocol XML generation needs `wayland-scanner` at build time — add build.rs or pre-generate headers.

---

## Phase 5 — LWSUI (controls, layout, grid, text)

**Objective**: Port the reusable UI library (controls, layout, text rendering, popups, context menus, bitmap presentation).

**TDD tests** (mirror `test_ui.cpp`, `test_grid.cpp`, `test_textbox.cpp`, `test_snapping.cpp`, `test_hosted_windows.cpp`, `test_owned_windows.cpp`, `test_external_loop.cpp`, `test_popup.cpp`, `test_resize_jitter.cpp`, `test_showcase.cpp`, `test_ui_reuse.cpp`):
- Controls: Button, Label, TextBox (single/multiline), Slider, ComboBox, CheckBox, Radio, Image, GlyphButton
- Layout: StackPanel, DockPanel, FlowPanel, SplitPanel, Panel
- GridView: typed editable tables, full-row/multi-row selection, column move/resize/sort, pinned columns, virtual scrolling
- TextBox: multiline wrap, CRLF/CR→LF normalization, Enter/Ctrl+Enter/Escape/Tab, clipboard, placeholder, highlighting
- Snapping: modes (Disabled/ScreenEdges/OtherWindows/ScreenEdgesAndOtherWindows), roles (Independent/Leader/Follower), attachment/detachment, `EventSnappingStateChanged`
- Context menus: `SetContextMenuProvider`, Cut/Copy/Paste/Select All, programmatic show/close
- Menu-bar: window controls (minimize/maximize/draggable/close), icons, content, double-click maximize
- Live resize redraw: `SetRedrawOnResize(true)`
- Canvas: Win32 (D2D/DWrite) and Wayland backends
- External native parents: `Win32::CreateChild` under external HWND

**Rust design**:
- Controls as `struct`s with `Rc<RefCell<>>` or `Arc<Mutex<>>` for parent/child ownership
- Layout: measure/arrange pass, intrinsic widths, ratio-based split
- GridView: virtual scroll model, `Box<dyn CellRenderer>` / `Box<dyn CellEditor>`
- Text rendering: no JSON dependency; font loading via `fontdue` or platform APIs

**Definition of done**: `rust/tests/test_ui.rs` and `rust/tests/test_grid.rs` pass; `lws-ui` compiles on Win32/Wayland; C++ LWSUI demo parity (simple example, grid demo, scroll demo, snapping demo, showcase).

**Risks**: LWSUI is the largest subsystem (~20 source files + demos). Consider deferring demos until core UI tests pass.

---

## Phase 6 — Parity & cutover

**Objective**: Verify Rust matches C++ behavior across all test suites; decide cutover point.

**Tasks**:
1. Run full C++ test suite (`ctest`) and full Rust test suite (`cargo test`) — both green.
2. Compare test-by-test: every C++ test case has a Rust equivalent; document any intentional divergences (e.g., API ergonomics improvements).
3. Performance check: `test_dispatch_performance.cpp` equivalent — Rust dispatch should not regress vs C++.
4. Update README quick-start with Rust example.
5. Decide: (a) keep both builds long-term, (b) cut over to Rust-only and remove CMake, or (c) maintain C++ as maintenance branch.

**Definition of done**: Both suites green; performance parity documented; cutover decision made.

---

## TDD cycle (every phase)

1. **Read** the corresponding C++ test file to extract behavioral requirements.
2. **Write** a failing Rust test in `rust/tests/` mirroring one C++ `TEST_CASE`.
3. **Implement** minimal code in the target crate to make it pass.
4. **Run** `cargo test` — test passes.
5. **Refactor** for idiomatic Rust (clippy, `cargo fmt`).
6. **Repeat** for next test case.
7. **Commit** only when explicitly requested (this plan makes no commits).

---

## Validation gates

| Gate | When | Criterion |
|---|---|---|
| Build | Every phase | `cargo build --workspace` clean, no warnings denied |
| Test | Every phase | `cargo test` all tests in phase pass |
| Clippy | Every phase | `cargo clippy --all-targets` clean |
| Format | Every phase | `cargo fmt --check` clean |
| C++ parity | End of each backend phase | C++ `ctest` still passes (CMake untouched) |
| Cutover | Phase 6 | Rust suite ≥ C++ suite coverage; decision recorded |

---

## Open questions (unresolved)

1. **Listener state storage**: `Arc<Mutex<Vec<Weak<Listener>>>>` vs slotmap/generational arena — affects `EventConnection` handle design. Recommended: prototype with `Arc<Mutex<Vec<...>>>` first, measure contention in `test_dispatch_performance`.
2. **Window ↔ Context borrowing**: `Window` borrows `PlatformContext`; context mutates listener state during dispatch. Likely need `Mutex` on context's listener registry or split into immutable handle + mutable state. Recommended: prototype in Phase 3.
3. **External dependencies**: `windows` crate (Win32), `wayland-client` (Wayland), `crossbeam-channel` (tasks), `bitflags` or manual (flags). Recommended: minimize external crates; use `std` + FFI where possible.
4. **Wayland protocol generation**: build.rs invoking `wayland-scanner` vs pre-generated `.rs` files. Recommended: pre-generate to avoid build-time tool dependency.
5. **Cutover decision**: keep both builds or Rust-only. Defer to Phase 6.

---

**Next step**: Begin Phase 0. Write `rust/Cargo.toml` workspace and `rust/lws-core/src/lib.rs` stub, then add the first failing test from `test_unit.cpp` concepts.

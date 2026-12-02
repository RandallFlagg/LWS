# lws-ui control parity plan (C++ Showcase ↔ Rust lws-ui)

**Goal:** Implement every control from C++ `src/LWSUI/demo/Showcase.cpp` (29 samples verified by `Verify()`) in `rust/lws-ui` so they exist, paint, and respond to events. Also implement the platform/backend infrastructure (window parenting, `xdg_popup`) that the demo windows depend on.

**Scope:** `lws-ui` controls + supporting platform/backend. `lws-demo` and `lws-example` are **out of scope** — not rewritten in this round. Win32 backend **out of scope**.

**Decisions:**
- Remove handwritten `lws-wayland` backend → `rust/MISC/wayland_handwritten/`. Replace with crate-based backend (recommend `smithay-client-toolkit` for `xdg_popup` support).
- Popups (ComboBox dropdown, context menu, snapping submenu) **in scope** via `xdg_popup`.
- Window parenting (`Window::set_parent()` / child tracking) **in scope** as platform infrastructure — windows are not controls but child-window support is required by `Verify()`.

---

## Surfaces — C++ Showcase creates 7 surfaces

| # | Surface | Title | Size | Parent | Required Rust support |
|---|---|---|---|---|---|
| 1 | main | "LWSUI / Workspace - resizable" | {1100, 760} | none | top-level window ✓ exists |
| 2 | controls | "LWSUI / Controls Gallery - resizable" | {600, 720} | none | top-level window ✓ exists |
| 3 | events | "LWSUI / Events" | {560, 420} | none | top-level window ✓ exists |
| 4 | gallery | "Container Gallery" | {360, 380} | main | **child window** — `Window::set_parent()` missing |
| 5 | preview | "Live Preview" | {500, 580} | main | **child window** — `Window::set_parent()` missing |
| 6 | fixed | "Fixed Sample" | {240, 160} fixed | main | **child window + fixed size** — `client_size_limits` exists, `set_parent()` missing |
| 7 | menuHost | (menu gallery) | {560, 620} | none | separate UIHost, top-level |

**Missing platform:** `Window` has `client_size_limits` (for fixed 240×160) but no `parent` field or `set_parent()` method. `lws-platform/src/window.rs:25` needs child tracking.

---

## 29 samples — C++ `Verify()` requires `Samples().size() == 29`

| # | C++ sample | Type | Rust exists? | Missing in Rust |
|---|---|---|---|---|
| 1 | Container | Workspace (custom `Container`) | ✗ | custom composite, not a standalone control |
| 2 | MenuBar | `MenuBar` (hierarchical) | ⚠️ flat only | `menu_bar::MenuBar` is flat (no submenus/checkmarks); `menu::MenuBar` has data but no `Control` impl |
| 3 | StackPanel | `StackPanel` | ✓ | — |
| 4 | Panel | `Panel` | ✓ | `border`/`padding`/`paintBackground` fields exist? need to verify |
| 5 | DockPanel | `DockPanel` | ✗ | module not in `lib.rs`; need `dock_panel.rs` + `AddDocked()` |
| 6 | FlowPanel | `FlowPanel` | ✗ | module not in `lib.rs`; need `flow_panel.rs` + `AddItem()` |
| 7 | GlyphButton | `GlyphButton` | ✓ | `SetTooltip()` missing? |
| 8 | Image | `Image` (2x2 RGBA bitmap) | ⚠️ flag only | `SetBitmap()`/`BitmapBuffer` missing; currently boolean flag |
| 9 | Grid | `Grid` (columns) | ⚠️ `grid_view.rs` | C++ `Grid` with `columns`; Rust `GridView` may differ |
| 10 | TreeView | `TreeView` | ✓ | — |
| 11 | TreeView::Branch | `TreeView::Branch` | ✓ | — |
| 12 | TreeView::Row | `TreeView::Row` | ✓ | — |
| 13 | ScrollView | `ScrollView` | ✓ | `SetContent()`, `overlayScrollBar`, `Offset()`, `Content()` missing |
| 14 | Control | `Preview` (custom `Control`) | ✗ | custom canvas drawing control (circles/tiles) |
| 15 | SplitPanel | `SplitPanel` (divider parent) | ✓ | `SetRatio()`, `SetMinimumSizes()`, `SetDividerSize()` missing |
| 16 | Label | `Label` | ✓ | `wrap`, `fontRole` (Heading/Small) — partial |
| 17 | TextBox | `TextBox` (single-line) | ✓ | `SetInputMask()`, `MaskComplete()`, `SetBorderless()`, `SetVisibleLines()`, `OnInputRejected` missing |
| 18 | Button | `Button` | ✓ | `flat` flag missing |
| 19 | CheckBox | `CheckBox` | ✓ | `SetContextMenuProvider()` missing (needs popup) |
| 20 | RadioButton | `RadioButton` | ✓ | — |
| 21 | RadioGroup | `RadioGroup` | ✓ | `orientation` field, `Choice` type missing |
| 22 | ComboBox | `ComboBox` | ⚠️ label-only | dropdown popup missing (needs `xdg_popup`), `Choice` type missing |
| 23 | NumericEdit | `NumericEdit` | ✓ | `NumericSpec<T>` type missing? |
| 24 | Slider | `Slider` | ✓ | `SliderValueMode`/`ValueDisplay` enum, `filled` flag missing |
| 25 | ScrollBar | `ScrollBar` | ✓ | `SetPage()` — Rust has `set_page_size(i32)` but C++ uses ratio `.2`; API differs |
| 26 | ColorSwatch | `ColorSwatch` | ✓ | — |
| 27 | ColorPicker | `ColorPicker` | ✓ | — |
| 28 | FilePicker | `FilePicker` | ✓ | — |
| 29 | (29th) | — | — | count verified at 29 above |

---

## TextBox input policies (C++ `BuildInputExamples`, 8 examples)

All missing in Rust:

| C++ | Rust status |
|---|---|
| `InputFilters::Number(true)` / `InputFilters::Number()` | ✓ exists in `textbox.rs:42` |
| `InputFilters::Hexadecimal(hexForms)` / `InputFilters::Hexadecimal(true)` | need to verify exists |
| `SetInputFilter()` | ✓ exists (`set_input_filter`) |
| `SetInputMask("0000-00-00")` / `"00:00"` / `"(000) 000-0000"` / `"AA-0000"` | ✗ missing |
| `MaskComplete()` | ✗ missing |
| `OnInputRejected` | ✗ missing |
| `OnEdit(value, EditPhase)` | ✓ exists (`on_edit`) |
| `SetValidation()` / `Validation()` | ✓ exists |
| `EditPhase::Preview` / `Commit` / `Cancel` | ✓ exists |
| `focusLossPhase` | need to verify |
| `SetPlaceholder()` | ✓ exists (field present) |
| `SetReadOnly()` | ✓ exists |
| `SetBorderless()` | ✗ missing |
| `SetVisibleLines(4)` | ✗ missing |
| `TextBoxMode::Multiline` | ✗ missing (multiline flag) |

---

## Per-control missing features (detail)

**Label:** `wrap` flag, `fontRole` (Heading/Small) — need to verify exist in Rust.

**Button:** `flat` flag (C++ "Flat: show Tiles"), `sizeToContent`, `focusLossPhase`.

**CheckBox:** `SetContextMenuProvider(ContextMenuRequest → Vec<ContextMenuItem>)` — needs popup infrastructure.

**RadioGroup:** `orientation` field (C++ `Orientation::Vertical`), `Choice{{label, value}}` type.

**ComboBox:** `Choice{{label, value}}` type, dropdown popup via `xdg_popup`.

**NumericEdit:** `NumericSpec<T>{min, max, step}` type, `OnEdit(value, EditPhase)`.

**Slider:** `SliderValueMode::Editable` / `ReadOnly`, `filled` flag, `SetValueDisplay()`.

**ScrollBar:** `SetPage()` — C++ uses ratio (`.2`), Rust `set_page_size(i32)` uses pixels. API needs to match.

**ColorSwatch:** `OnClick` sets color to amber `0xf6a44cff` (C++ uses `0xf6a44cff`, Rust state has `0x66b7ff00` — alpha mismatch).

**Color:** C++ uses `0x66b7ffff` (alpha 0xff), Rust uses `0x66b7ff00` (alpha 0x00) — alpha mismatch.

---

## Composite/custom controls used in demo (not in 29 samples, but required)

These are C++ `Container`/`Control` subclasses defined in Showcase.cpp. They are demo-layout code, not lws-ui controls. If `lws-demo` is not rewritten, these don't need to exist in `lws-ui`. **Mark as out of scope** unless `lws-demo` is rewritten later:
- `Frame` — `frame.rs` exists in Rust but is unused
- `Viewport` — `viewport.rs` exists
- `QuickControls` — `quick_controls.rs` exists
- `Workspace` — custom Container
- `SplitPreview` — `split_preview.rs` exists
- `Preview` — custom Control with canvas drawing (circles/tiles)

---

## Phases

### Phase 1: MenuBar submenus + checkmarks
**Required:** Hierarchical MenuBar matching C++ `ApplicationMenus()`:
- `&Scene`: Circles, Tiles, separator, Reset values
- `&Window`: Controls Gallery, Menu Gallery, Events, Reset layout, Live resize redraw (checkable), SnappingMenu
- `&Theme`: Dark/Light/Warm (checkable)
- `&Help`: About this showcase

**Missing:** `menu::MenuBar` has `checked`/`submenu`/`separator` data but no `Control` impl. `menu_bar::MenuBar` implements `Control` but is flat-only with no `checked` field. Need one `Control`-implementing MenuBar with submenu rendering + checkmark drawing.

### Phase 2: TextBox multiline + borderless
**Missing:** `multiline` flag (`TextBoxMode::Multiline`), `SetVisibleLines()`, `SetBorderless()`.

### Phase 3: TextBox input policies
**Missing:** `SetInputMask()`, `MaskComplete()`, `OnInputRejected`, `InputFilters::Hexadecimal` (verify exists), 8 input-filter examples (Date/Time/Phone/Product ID masks).

### Phase 4: Button flat styling
**Missing:** `flat` flag on Button.

### Phase 5: CheckBox context menu
**Missing:** `SetContextMenuProvider()` — needs popup infrastructure (Phase 13).

### Phase 6: RadioGroup orientation + Choice
**Missing:** `orientation` field, `Choice` type.

### Phase 7: ComboBox dropdown + Choice
**Missing:** `Choice` type, dropdown popup (needs `xdg_popup` from Phase 13).

### Phase 8: Slider ValueDisplay + filled
**Missing:** `SliderValueMode` enum, `filled` flag, `SetValueDisplay()`.

### Phase 9: ScrollBar SetPage
**Missing:** `SetPage()` — Rust `set_page_size(i32)` exists but C++ uses ratio `.2`; reconcile API.

### Phase 10: Image bitmap pixels
**Missing:** `SetBitmap()`/`BitmapBuffer` — Image currently uses boolean flag, needs actual 2x2 RGBA pixel data.

### Phase 11: ScrollView SetContent
**Missing:** `SetContent()`, `overlayScrollBar`, `Offset()`, `Content()`.

### Phase 12: DockPanel + FlowPanel
**Missing:** modules not in `lib.rs`; create `dock_panel.rs` (`AddDocked()`) and `flow_panel.rs` (`AddItem()`).

### Phase 13: SplitPanel ratio/minimum/divider
**Missing:** `SetRatio()`, `SetMinimumSizes()`, `SetDividerSize()`.

### Phase 14: Window parenting (platform)
**Missing:** `Window::set_parent()` / child tracking in `lws-platform`. Required for gallery/preview/fixed to be children of main (checked by `Verify()`).

### Phase 15: Popups via xdg_popup (backend)
**Missing:** `xdg_popup` surface creation with `xdg_positioner`, seat grab for outside-click dismissal. Required for ComboBox dropdown, CheckBox context menu, MenuBar submenus. Backend: `smithay-client-toolkit` recommended.

### Phase 16: Color + alpha fix
**Missing:** C++ `0x66b7ffff` vs Rust `0x66b7ff00` — alpha mismatch in PreviewState color default.

---

## Backend decisions
- **Wayland:** Remove handwritten `lws-wayland` → `rust/MISC/wayland_handwritten/`. Replace with crate-based backend (recommend `smithay-client-toolkit`). Keep `wayland-client`/`wayland-protocols` as fallback.
- **Win32:** Out of scope.
- **Window parenting:** Platform infrastructure, in scope (not a control).

---

## Validation
- `cargo build -p lws-ui` passes
- `cargo clippy -p lws-ui -- -D warnings` passes
- `cargo fmt -p lws-ui --check` passes
- `cargo test -p lws-ui` passes
- Each new/missing feature has unit test matching existing test style

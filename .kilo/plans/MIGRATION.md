# LWS C++26 → Rust Migration Plan — Demo Parity Phase

## Problem

The Rust `lws-demo` shows **only one `Label`** ("LWSUI Demo") in a single window. The C++ `Showcase` demonstrates **~29 controls across 6 native windows** with menu bars, context menus, split panels, text boxes, sliders, color pickers, file pickers, tree views, scroll views, grids, and more. The Rust port is not in parity — almost nothing is visible.

## Goal

Make `lws-demo` render the same control catalog as the C++ Showcase so that both produce visually equivalent output on the live Wayland compositor.

## Gap Analysis

### Controls entirely missing from Rust `lws-ui`

| C++ Control | Rust Equivalent | Status |
|-------------|----------------|--------|
| ColorSwatch | none | MISSING |
| ColorPicker | none | MISSING |
| FilePicker | none | MISSING |
| TreeView | none | MISSING |
| ScrollView | none | MISSING |
| Viewport (layout panel) | none | MISSING |
| MenuBar (native menu bar with items) | `menu.rs` exists but only has `MenuItem`/`ContextMenu`, no `MenuBar` control | PARTIAL |
| SplitPreview (preview container) | none | MISSING |

### Controls present in Rust but missing `paint()`

| Control | File | Paint Status |
|---------|------|--------------|
| TextBox | `textbox.rs` | NO paint |
| Slider | `slider.rs` | NO paint |
| NumericEdit | `numeric_edit.rs` | NO paint |
| GridView | `grid_view.rs` | NO paint |

### Layout panels present but minimal paint

| Panel | File | Status |
|-------|------|--------|
| SplitPanel | `layout.rs` | No `paint()` (delegates to children — OK) |
| DockPanel | `layout.rs` | No `paint()` (delegates — OK) |
| FlowPanel | `layout.rs` | No `paint()` (delegates — OK) |

### `lws-demo` content

| C++ Showcase | Rust `lws-demo` |
|-------------|-----------------|
| 6 native windows | 1 window |
| MenuBar with Scene/Window/Theme/Help | none |
| ~29 controls | 1 Label |
| SplitPanel workspace | none |
| Controls Gallery | none |
| Container Gallery | none |
| Live Preview | none |
| Events window | none |

## Plan

### Task 1: Implement missing controls

Create new files in `lws-ui/src/`:

1. **`color_swatch.rs`** — `ColorSwatch` control: small colored square, clickable, emits `OnClick` with color value
2. **`color_picker.rs`** — `ColorPicker` control: hex text + RGB/HSL popup preview, `OnEdit` with color value, cancel restores
3. **`file_picker.rs`** — `FilePicker` control: text field + Browse button, `OnEdit` with path string, F4 to browse
4. **`tree_view.rs`** — `TreeView` control with `Branch` and `Row` items, expand/collapse, `OnExpanded` event
5. **`scroll_view.rs`** — `ScrollView` control: scrollable viewport with optional overlay/reserved scrollbar, `SetContent`, `SetOffset`
6. **`viewport.rs`** — `Viewport` layout panel: fixed-size child viewport within a parent
7. **`menu_bar.rs`** — `MenuBar` control: native-style menu bar with items, submenus, separators, checkable items

Register all new modules in `lib.rs`.

### Task 2: Add `paint()` to controls lacking it

1. **`textbox.rs`** — `TextBox::paint()`: draw field surface, border, text cursor/selection, placeholder text when empty
2. **`slider.rs`** — `Slider::paint()`: draw track, thumb (filled or outline), value text (editable/readonly/none)
3. **`numeric_edit.rs`** — `NumericEdit::paint()`: draw field surface, text value, up/down rocker buttons
4. **`grid_view.rs`** — `GridView::paint()`: draw column headers, grid lines, cell text

### Task 3: Rewrite `lws-demo` to mirror C++ Showcase

Replace `lws-demo/src/main.rs` with a multi-window demo that builds:

1. **Main workspace window** — SplitPanel with toolbar buttons, note label, status label, left pane (Container Gallery), right pane (Live Preview), fixed sample pane
2. **Controls Gallery window** — StackPanel with all control example cards (Label, TextBox variants, Button variants, CheckBox, RadioButton, RadioGroup, ComboBox, NumericEdit, Slider, ScrollBar, ColorSwatch, ColorPicker, FilePicker)
3. **Container Gallery window** — DockPanel with FlowPanel, Panel, Grid, TreeView, ScrollView, Image
4. **Live Preview window** — Custom drawing control (circles/tiles), QuickControls (CheckBox, Slider, Button), labels
5. **Events window** — DockPanel with Clear log button + multiline readonly TextBox
6. **MenuBar** — Scene (Circles/Tiles), Window (show/hide galleries), Theme (Dark/Light/Warm), Help (About)

Each control should be wired to update a shared preview state (like C++ `PreviewState`).

### Task 4: Add tests

- `test_color_swatch.rs` — paint produces visible pixels
- `test_color_picker.rs` — paint produces visible pixels
- `test_file_picker.rs` — paint produces visible pixels
- `test_tree_view.rs` — paint produces visible pixels
- `test_scroll_view.rs` — paint produces visible pixels
- `test_menu_bar.rs` — paint produces visible pixels
- `test_textbox_paint.rs` — TextBox paint renders text
- `test_slider_paint.rs` — Slider paint renders track+thumb
- `test_numeric_edit_paint.rs` — NumericEdit paint renders value
- `test_grid_view_paint.rs` — GridView paint renders cells

### Task 5: Validation gates

- `cargo build --workspace` — clean
- `cargo clippy --workspace -- -D warnings` — clean
- `cargo fmt --check` — clean
- `cargo test --workspace` — all tests pass
- `lws-demo` runs against live Wayland compositor, window shows multiple controls with visible text and graphics

## Files to create

```
rust/lws-ui/src/color_swatch.rs    (new)
rust/lws-ui/src/color_picker.rs    (new)
rust/lws-ui/src/file_picker.rs     (new)
rust/lws-ui/src/tree_view.rs       (new)
rust/lws-ui/src/scroll_view.rs     (new)
rust/lws-ui/src/viewport.rs        (new)
rust/lws-ui/src/menu_bar.rs        (new)
rust/lws-ui/tests/test_color_swatch.rs    (new)
rust/lws-ui/tests/test_color_picker.rs    (new)
rust/lws-ui/tests/test_file_picker.rs     (new)
rust/lws-ui/tests/test_tree_view.rs       (new)
rust/lws-ui/tests/test_scroll_view.rs     (new)
rust/lws-ui/tests/test_menu_bar.rs        (new)
rust/lws-ui/tests/test_textbox_paint.rs   (new)
rust/lws-ui/tests/test_slider_paint.rs    (new)
rust/lws-ui/tests/test_numeric_edit_paint.rs (new)
rust/lws-ui/tests/test_grid_view_paint.rs (new)
```

## Files to modify

```
rust/lws-ui/src/lib.rs              — register 7 new modules
rust/lws-ui/src/textbox.rs          — add paint()
rust/lws-ui/src/slider.rs           — add paint()
rust/lws-ui/src/numeric_edit.rs     — add paint()
rust/lws-ui/src/grid_view.rs        — add paint()
rust/lws-demo/src/main.rs           — rewrite to multi-window showcase
```

## Dependencies

No new crates. All controls use existing `fontdue` text rendering, `Canvas` trait drawing primitives (`fill_rect`, `draw_rect`, `fill_circle`, `stroke_circle`, `draw_text`, `draw_bitmap`), and the `lws_core::bitmap::Color` type.

## Out of scope

- Win32 backend (deferred to next phase)
- Context menus (popup infrastructure exists in `host.rs`/`menu.rs` but full context menu UX is deferred)
- Multiple native windows on Wayland (the backend creates one window; multi-window support requires backend changes — deferred)
- Snapping menu, live resize redraw toggle

Note: Multi-window support on Wayland requires `lws-wayland` backend changes to support creating additional `wl_surface` + `xdg_toplevel` pairs. This plan focuses on making the single-window demo show all controls. Multi-window is deferred to the Win32/Wayland backend phase.

//! LWSUI Demo — port of C++ demo.cpp Showcase.
//!
//! Demonstrates all controls across multiple windows using UIHost, matching the
//! C++ Showcase layout and behavior as closely as the Rust backend allows.

use lws_core::bitmap::Color;
use lws_core::enums::WindowStyleFlags;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::window_types::{LogicalSize, Point, Rect};
use lws_platform::backend::Backend;
use lws_platform::platform_context::PlatformContext;
use lws_platform::window::Window;
use lws_ui::canvas::RasterCanvas;
use lws_ui::control::Control;
use lws_ui::glyph_button::Glyph;
use lws_ui::glyph_button::GlyphButton;
use lws_ui::host::UIHost;
use lws_ui::label::Label;
use lws_ui::layout::SplitPanel;
use lws_ui::menu_bar::{MenuBar, MenuItem};
use lws_ui::quick_controls::QuickControls;
use lws_ui::radio_button::RadioButton;
use lws_ui::split_preview::SplitPreview;
use lws_ui::stack_panel::{StackDirection, StackPanel};
use lws_ui::textbox::{EditPhase, TextBox};
use lws_ui::theme::{Theme, ThemePreset};
use lws_ui::viewport::Viewport;
use lws_ui::{
    checkbox::CheckBox,
    color_picker::ColorPicker,
    color_swatch::ColorSwatch,
    combo_box::Choice as ComboChoice,
    combo_box::ComboBox,
    file_picker::FilePicker,
    grid_view::GridView,
    image::Image,
    numeric_edit::NumericEdit,
    numeric_edit::NumericSpec,
    panel::Panel,
    radio_group::{Choice, RadioGroup},
    scroll_bar::ScrollBar,
    scroll_view::ScrollView,
    slider::Slider,
    tree_view::TreeView,
};
use std::cell::RefCell;
use std::rc::Rc;

fn refresh_hosts(hosts: &[Rc<UIHost>]) {
    for h in hosts {
        h.invalidate(true);
        h.update();
    }
}

// ---------------------------------------------------------------------------
// HandleControl — wraps Rc<RefCell<T>> as a Control
// ---------------------------------------------------------------------------

struct HandleControl<T: Control + 'static> {
    inner: Rc<RefCell<T>>,
}

impl<T: Control + 'static> HandleControl<T> {
    fn wrap(control: T) -> (Rc<RefCell<T>>, Box<dyn Control + 'static>) {
        let inner = Rc::new(RefCell::new(control));
        (Rc::clone(&inner), Box::new(Self { inner }))
    }
}

impl<T: Control + 'static> Control for HandleControl<T> {
    fn desired_size(&self) -> LogicalSize {
        self.inner.borrow().desired_size()
    }
    fn min_size(&self) -> LogicalSize {
        self.inner.borrow().min_size()
    }
    fn set_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.inner.borrow_mut().set_rect(x, y, w, h);
    }
    fn rect(&self) -> (i32, i32, i32, i32) {
        self.inner.borrow().rect()
    }
    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        self.inner.borrow_mut().handle_event(event)
    }
    fn paint(&self, canvas: &dyn lws_ui::canvas::Canvas) {
        self.inner.borrow().paint(canvas);
    }
    fn is_enabled(&self) -> bool {
        self.inner.borrow().is_enabled()
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.inner.borrow_mut().set_enabled(enabled);
    }
    fn is_visible(&self) -> bool {
        self.inner.borrow().is_visible()
    }
    fn set_visible(&mut self, visible: bool) {
        self.inner.borrow_mut().set_visible(visible);
    }
}

// ---------------------------------------------------------------------------
// Shared state — mirrors C++ PreviewState
// ---------------------------------------------------------------------------

#[allow(dead_code)]
struct DemoState {
    title: String,
    scene: String,
    quality: String,
    file: String,
    notes: String,
    opacity: f64,
    scale: f64,
    count: i64,
    enabled: bool,
    color: Color,
    theme: ThemePreset,
    event_log: Vec<String>,
    max_events: usize,
    live_resize: bool,
}

impl DemoState {
    fn new() -> Self {
        Self {
            title: "A connected showcase".to_string(),
            scene: "Circles".to_string(),
            quality: "Balanced".to_string(),
            file: String::new(),
            notes: "Scene notes\nEnter adds a line. Ctrl+Enter commits; Escape restores the draft.\n\nResize this gallery to see wrapping, or add more lines to scroll."
                .to_string(),
            opacity: 0.85,
            scale: 1.0,
            count: 5,
            enabled: true,
            color: Color::new(0x66, 0xb7, 0xff, 255),
            theme: ThemePreset::Light,
            event_log: Vec::new(),
            max_events: 200,
            live_resize: false,
        }
    }

    fn recent_events(&self, count: usize) -> String {
        self.event_log
            .iter()
            .rev()
            .take(count)
            .map(|entry| format!("{}\n", entry))
            .collect()
    }

    fn summary(&self) -> String {
        format!(
            "{} | {} shapes | opacity {:.2} | scale {:.2} | {}",
            self.scene,
            self.count,
            self.opacity,
            self.scale,
            if self.enabled { "enabled" } else { "disabled" }
        )
    }

    fn details_text(&self) -> String {
        format!(
            "{} | {} | {} shapes\n{}\nCustom Control / Canvas.",
            self.scene,
            self.quality,
            self.count,
            if self.file.is_empty() {
                "No file selected"
            } else {
                self.file.as_str()
            }
        )
    }
}

// ---------------------------------------------------------------------------
// SharedTextBox — Rc<RefCell<TextBox>> as a Control, for shared events logging
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct SharedTextBox {
    inner: Rc<RefCell<TextBox>>,
}

impl SharedTextBox {
    fn new(text: &str) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            inner: Rc::new(RefCell::new(TextBox::with_text(text))),
        }))
    }

    fn set_text(&self, text: &str) {
        self.inner.borrow_mut().set_text(text);
    }
}

impl Control for SharedTextBox {
    fn desired_size(&self) -> LogicalSize {
        self.inner.borrow().desired_size()
    }
    fn min_size(&self) -> LogicalSize {
        self.inner.borrow().min_size()
    }
    fn set_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.inner.borrow_mut().set_rect(x, y, w, h);
    }
    fn rect(&self) -> (i32, i32, i32, i32) {
        self.inner.borrow().rect()
    }
    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        self.inner.borrow_mut().handle_event(event)
    }
    fn paint(&self, canvas: &dyn lws_ui::canvas::Canvas) {
        self.inner.borrow().paint(canvas);
    }
    fn is_enabled(&self) -> bool {
        self.inner.borrow().is_enabled()
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.inner.borrow_mut().set_enabled(enabled);
    }
    fn is_visible(&self) -> bool {
        self.inner.borrow().is_visible()
    }
    fn set_visible(&mut self, visible: bool) {
        self.inner.borrow_mut().set_visible(visible);
    }
}

// ---------------------------------------------------------------------------
// Preview control — draws circles or tiles like C++ Preview::OnRender
// ---------------------------------------------------------------------------

struct Preview {
    base: lws_ui::control::BaseControl,
    state: Rc<RefCell<DemoState>>,
}

impl Preview {
    fn new(state: Rc<RefCell<DemoState>>) -> Self {
        Self {
            base: lws_ui::control::BaseControl::new(400, 300),
            state,
        }
    }
}

impl Control for Preview {
    fn desired_size(&self) -> LogicalSize {
        self.base.desired_size()
    }
    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(200, 150)
    }
    fn set_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.base.set_rect(x, y, w, h);
    }
    fn rect(&self) -> (i32, i32, i32, i32) {
        self.base.rect()
    }
    fn handle_event(&mut self, _event: &AnyEvent) -> EventResponse {
        EventResponse::Unhandled
    }
    fn paint(&self, canvas: &dyn lws_ui::canvas::Canvas) {
        let s = self.state.borrow();
        let b = self.base.rect();
        let bg = if s.theme == ThemePreset::Dark {
            Color::new(30, 30, 30, 255)
        } else {
            Color::new(255, 255, 255, 255)
        };
        let fg = if s.theme == ThemePreset::Dark {
            Color::new(255, 255, 255, 255)
        } else {
            Color::new(0, 0, 0, 255)
        };
        let rect = Rect::new(Point::new(b.0, b.1), LogicalSize::new(b.2, b.3));
        let _ = canvas.fill_rect(rect, bg);

        let title = s.title.as_str();
        let title_h = canvas.measure_text_height(title, (b.2 as f64 - 32.0).max(1.0), 14.0);
        let _ = canvas.draw_text(title, Point::new(b.0 + 16, b.1 + 16), fg, 14.0);

        let columns = ((b.2 as f64 - 32.0) / 64.0).clamp(1.0, 4.0) as i64;
        let rows = ((s.count as f64) / (columns as f64)).ceil() as i64;
        let max_rad = ((b.2 as f64 - 32.0) / (2.0 * columns as f64) - 8.0)
            .max((b.3 as f64 - title_h - 48.0) / (2.0 * rows as f64) - 7.0)
            .max(4.0);
        let radius = (18.0 * s.scale).clamp(4.0, max_rad);

        let color = if s.enabled {
            Color::new(s.color.r, s.color.g, s.color.b, (s.opacity * 255.0) as u8)
        } else {
            Color::new(160, 160, 160, 255)
        };

        for i in 0..s.count {
            let x = b.0 as f64
                + 16.0
                + ((i % columns) as f64 + 0.5) * ((b.2 as f64 - 32.0) / columns as f64);
            let y =
                b.1 as f64 + title_h + 32.0 + radius + (i / columns) as f64 * (2.0 * radius + 14.0);
            if s.scene == "Tiles" {
                let _ = canvas.fill_rect(
                    Rect::new(
                        Point::new(x as i32 - radius as i32, y as i32 - radius as i32),
                        LogicalSize::new((radius * 2.0) as i32, (radius * 2.0) as i32),
                    ),
                    color,
                );
            } else {
                let _ = canvas.fill_circle(Point::new(x as i32, y as i32), radius, color);
                let _ = canvas.stroke_circle(Point::new(x as i32, y as i32), radius, 1.0, fg);
            }
        }
        drop(s);
    }
    fn is_enabled(&self) -> bool {
        self.base.enabled
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
    }
    fn is_visible(&self) -> bool {
        self.base.visible
    }
    fn set_visible(&mut self, visible: bool) {
        self.base.set_visible(visible);
    }
}

// ---------------------------------------------------------------------------
// SplitPanelHandle — wraps Rc<RefCell<SplitPanel>> as a Control
// ---------------------------------------------------------------------------

struct SplitPanelHandle(Rc<RefCell<SplitPanel>>);

impl Control for SplitPanelHandle {
    fn desired_size(&self) -> LogicalSize {
        self.0.borrow().desired_size()
    }
    fn min_size(&self) -> LogicalSize {
        self.0.borrow().min_size()
    }
    fn set_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.0.borrow_mut().set_rect(x, y, w, h);
    }
    fn rect(&self) -> (i32, i32, i32, i32) {
        self.0.borrow().rect()
    }
    fn handle_event(&mut self, event: &AnyEvent) -> EventResponse {
        self.0.borrow_mut().handle_event(event)
    }
    fn paint(&self, canvas: &dyn lws_ui::canvas::Canvas) {
        self.0.borrow().paint(canvas);
    }
    fn is_enabled(&self) -> bool {
        self.0.borrow().is_enabled()
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.0.borrow_mut().set_enabled(enabled);
    }
    fn is_visible(&self) -> bool {
        self.0.borrow().is_visible()
    }
    fn set_visible(&mut self, visible: bool) {
        self.0.borrow_mut().set_visible(visible);
    }
}

// ---------------------------------------------------------------------------
// Backend
// ---------------------------------------------------------------------------

fn create_backend() -> Box<dyn Backend> {
    #[cfg(target_os = "windows")]
    {
        Box::new(lws_win32::WindowBackendWin32::new())
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(lws_wayland::WindowBackendWayland::new())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        compile_error!("lws-demo only supports Windows and Linux");
    }
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

struct App {
    context: Rc<RefCell<PlatformContext>>,
    state: Rc<RefCell<DemoState>>,
    windows: Vec<Rc<RefCell<Window>>>,
    hosts: Vec<Rc<UIHost>>,
    events: Rc<RefCell<SharedTextBox>>,
    enabled_cb: Rc<RefCell<CheckBox>>,
    opacity_sld: Rc<RefCell<Slider>>,
    filled_sld: Rc<RefCell<Slider>>,
    count_ne: Rc<RefCell<NumericEdit<i64>>>,
    scale_ne: Rc<RefCell<NumericEdit<f64>>>,
    quality_rg: Rc<RefCell<RadioGroup>>,
    scene_cb: Rc<RefCell<ComboBox>>,
    color_picker: Rc<RefCell<ColorPicker>>,
    title_tb: Rc<RefCell<TextBox>>,
    notes_tb: Rc<RefCell<TextBox>>,
    file_fp: Rc<RefCell<FilePicker>>,
    values_lbl: Rc<RefCell<Label>>,
    details_lbl: Rc<RefCell<Label>>,
    fixed_swatch: Rc<RefCell<ColorSwatch>>,
    activity_lbl: Rc<RefCell<Label>>,
    inspector_lbl: Rc<RefCell<Label>>,
    circle_radio: Rc<RefCell<RadioButton>>,
    tile_radio: Rc<RefCell<RadioButton>>,
    status_lbl: Rc<RefCell<Label>>,
    split_panel: Rc<RefCell<SplitPanel>>,
}

impl App {
    fn new() -> Self {
        let context = PlatformContext::new();
        context
            .borrow()
            .init(create_backend())
            .expect("Failed to initialize platform context");
        let state = Rc::new(RefCell::new(DemoState::new()));
        let events = SharedTextBox::new("Choose a scene, change a value, or run a menu command.");
        Self {
            context,
            state: Rc::clone(&state),
            windows: Vec::new(),
            hosts: Vec::new(),
            events: Rc::clone(&events),
            enabled_cb: Rc::new(RefCell::new(CheckBox::new("Enabled"))),
            opacity_sld: Rc::new(RefCell::new(Slider::new(0.0, 1.0, 0.85))),
            filled_sld: Rc::new(RefCell::new(Slider::new(0.0, 1.0, 0.85))),
            count_ne: Rc::new(RefCell::new(NumericEdit::new(NumericSpec::new(1, 12, 1)))),
            scale_ne: Rc::new(RefCell::new(NumericEdit::new(NumericSpec::new(
                0.5, 2.0, 0.1,
            )))),
            quality_rg: Rc::new(RefCell::new(RadioGroup::new())),
            scene_cb: Rc::new(RefCell::new(ComboBox::new(vec![
                ComboChoice::new("Circles", "Circles"),
                ComboChoice::new("Tiles", "Tiles"),
            ]))),
            color_picker: Rc::new(RefCell::new(ColorPicker::new(Color::new(
                0x66, 0xb7, 0xff, 255,
            )))),
            title_tb: Rc::new(RefCell::new(TextBox::with_text("A connected showcase"))),
            notes_tb: Rc::new(RefCell::new(TextBox::with_text(
                "Scene notes\nEnter adds a line. Ctrl+Enter commits; Escape restores the draft.\n\nResize this gallery to see wrapping, or add more lines to scroll.",
            ))),
            file_fp: Rc::new(RefCell::new(FilePicker::new(""))),
            values_lbl: Rc::new(RefCell::new(Label::new(""))),
            details_lbl: Rc::new(RefCell::new(Label::new(""))),
            fixed_swatch: Rc::new(RefCell::new(ColorSwatch::new(Color::new(
                0x66, 0xb7, 0xff, 255,
            )))),
            activity_lbl: Rc::new(RefCell::new(Label::new(
                "No commands yet.\nTry Quick Controls.",
            ))),
            inspector_lbl: Rc::new(RefCell::new(Label::new(""))),
            circle_radio: Rc::new(RefCell::new(RadioButton::new("Circles", "scene"))),
            tile_radio: Rc::new(RefCell::new(RadioButton::new("Tiles", "scene"))),
            status_lbl: Rc::new(RefCell::new(Label::new(""))),
            split_panel: Rc::new(RefCell::new(SplitPanel::new())),
        }
    }

    fn create_window(&mut self, title: &str) -> (Rc<RefCell<Window>>, Rc<UIHost>) {
        let context = Rc::clone(&self.context);
        let window = Rc::new(RefCell::new(Window::new(&context)));
        window
            .borrow()
            .set_title(title)
            .expect("Failed to set title");
        window
            .borrow()
            .set_visible(true)
            .expect("Failed to show window");
        window
            .borrow()
            .set_styles(WindowStyleFlags::all())
            .expect("Failed to set window styles");

        let context_rc = Rc::clone(&context);
        window.borrow().listen(Box::new(move |event| {
            if matches!(event, AnyEvent::WindowDestroyed(_)) {
                context_rc.borrow().request_quit();
            }
            EventResponse::Unhandled
        }));

        if window.borrow().create().is_err() {
            eprintln!("Failed to create window: {}", title);
        }

        let theme = Theme::default_preset(ThemePreset::Light);
        let host = Rc::new(UIHost::new(&window, theme));
        self.windows.push(Rc::clone(&window));
        self.hosts.push(Rc::clone(&host));

        (window, host)
    }

    fn setup_canvas(&self, window: &Rc<RefCell<Window>>, host: &Rc<UIHost>) {
        let metrics = window
            .borrow()
            .get_client_area_metrics()
            .expect("client area");
        let w = metrics.pixels.map_or(800, |p| p.x).max(1);
        let h = metrics.pixels.map_or(600, |p| p.y).max(1);
        host.set_canvas(Box::new(RasterCanvas::new(w, h)));
        host.set_redraw_on_resize(true);
    }

    fn sync_controls(&self) {
        let s = self.state.borrow();
        self.enabled_cb.borrow_mut().set_checked(s.enabled);
        self.opacity_sld.borrow_mut().set_value(s.opacity);
        self.filled_sld.borrow_mut().set_value(s.opacity);
        self.count_ne.borrow_mut().set_value(s.count);
        self.scale_ne.borrow_mut().set_value(s.scale);

        let quality_id = match s.quality.as_str() {
            "Fast" => "Fast",
            "High" => "High",
            _ => "Balanced",
        };
        self.quality_rg.borrow_mut().set_value(quality_id);
        self.scene_cb.borrow_mut().set_value(&s.scene);
        self.circle_radio
            .borrow_mut()
            .set_selected(s.scene == "Circles");
        self.tile_radio
            .borrow_mut()
            .set_selected(s.scene == "Tiles");

        self.color_picker.borrow_mut().set_color(s.color);
        self.fixed_swatch.borrow_mut().set_color(s.color);

        self.title_tb.borrow_mut().set_text(&s.title);
        self.notes_tb.borrow_mut().set_text(&s.notes);
        self.file_fp.borrow_mut().set_path(&s.file);

        self.values_lbl.borrow_mut().set_text(&s.summary());
        self.details_lbl.borrow_mut().set_text(&s.details_text());
        self.inspector_lbl
            .borrow_mut()
            .set_text(&format!("Spans Drawing + Details.\n\n{}", s.summary()));
        self.activity_lbl
            .borrow_mut()
            .set_text(&s.recent_events(18));
        drop(s);
    }

    fn run(mut self) {
        // ==================================================================
        // Main workspace window — "LWSUI / Workspace - resizable"
        // ==================================================================
        let (main_window, main_host) = self.create_window("LWSUI / Workspace - resizable");
        self.setup_canvas(&main_window, &main_host);

        // Toolbar
        let mut toolbar = StackPanel::new();
        toolbar.direction = StackDirection::Horizontal;
        toolbar.spacing = 8;

        let ev = Rc::clone(&self.events);
        let _mh = Rc::clone(&main_host);
        let hosts = self.hosts.clone();
        let mut btn_gallery = lws_ui::control::Button::new("Controls Gallery");
        btn_gallery.on_click(move || {
            (*ev.borrow()).set_text("Controls Gallery");
            refresh_hosts(&hosts);
        });
        toolbar.add_child(Box::new(btn_gallery));

        let ev = Rc::clone(&self.events);
        let _mh = Rc::clone(&main_host);
        let hosts = self.hosts.clone();
        let mut btn_events = lws_ui::control::Button::new("Events");
        btn_events.on_click(move || {
            (*ev.borrow()).set_text("Events");
            refresh_hosts(&hosts);
        });
        toolbar.add_child(Box::new(btn_events));

        let ev = Rc::clone(&self.events);
        let _mh = Rc::clone(&main_host);
        let hosts = self.hosts.clone();
        let mut btn_reset = lws_ui::control::Button::new("Reset layout");
        btn_reset.on_click(move || {
            (*ev.borrow()).set_text("Reset layout");
            refresh_hosts(&hosts);
        });
        toolbar.add_child(Box::new(btn_reset));

        // Note label
        let note = Label::new(
            "Drag empty menu-bar space to move the window. The outer divider resizes native panes; inner dividers resize containers.",
        );
        // Status label
        let status_label = self.status_lbl.clone();
        let (_status_handle, status_box) = HandleControl::wrap(std::mem::replace(
            &mut *status_label.borrow_mut(),
            Label::new(""),
        ));

        // SplitPanel: Gallery | Preview
        let split = Rc::clone(&self.split_panel);
        split.borrow_mut().vertical = false;

        // Left: Gallery content (containers)
        let mut gallery_content = StackPanel::new();
        gallery_content.direction = StackDirection::Vertical;
        gallery_content.spacing = 12;

        let gallery_title = Label::new("Container Gallery");
        gallery_content.add_child(Box::new(gallery_title));

        let gallery_desc = Label::new(
            "One native child window, many ordinary controls. These nested containers share this pane's native surface.",
        );
        gallery_content.add_child(Box::new(gallery_desc));

        // Panel example
        let mut panel = Panel::new();
        panel.set_background(Color::new(245, 245, 245, 255));
        panel.set_border(Color::new(200, 200, 200, 255), 1);
        let panel_lbl = Label::new("Panel — bordered background container");
        panel.add_child(Box::new(panel_lbl));
        gallery_content.add_child(Box::new(panel));

        // GlyphButton example
        let glyph = GlyphButton::new(Glyph::DoubleChevronUp);
        gallery_content.add_child(Box::new(glyph));

        // Image example with bitmap
        let mut img = Image::new();
        img.set_bitmap(lws_core::bitmap::BitmapBuffer::new(
            vec![
                40, 140, 230, 255, 230, 140, 40, 255, 230, 140, 40, 255, 40, 140, 230, 255,
            ],
            2,
            2,
            8,
        ));
        gallery_content.add_child(Box::new(img));

        // Grid example
        let mut grid = GridView::new();
        grid.add_column("Layout");
        grid.add_column("Description");
        grid.add_row();
        grid.set_cell_value(0, 0, "Fixed + flexible");
        grid.add_row();
        grid.set_cell_value(1, 0, "Watch expand");
        gallery_content.add_child(Box::new(grid));

        // TreeView example
        let mut tree_root = lws_ui::tree_view::TreeNode::new("Container anatomy");
        tree_root.add_child(lws_ui::tree_view::TreeNode::new("Windows"));
        tree_root.add_child(lws_ui::tree_view::TreeNode::new("Nested StackPanel"));
        let tree = TreeView::new(tree_root);
        gallery_content.add_child(Box::new(tree));

        // TreeView Branch / Row example
        let mut branch = lws_ui::tree_view::Branch::new("Container anatomy");
        branch
            .content_mut()
            .add_child(Box::new(lws_ui::tree_view::Row::new(
                Box::new(Label::new("Windows")),
                Box::new(Label::new("1")),
            )));
        let ev_br = Rc::clone(&self.events);
        let hosts_br = self.hosts.clone();
        branch.on_expanded(move |on| {
            (*ev_br.borrow()).set_text(if on {
                "Branch expanded"
            } else {
                "Branch collapsed"
            });
            refresh_hosts(&hosts_br);
        });
        gallery_content.add_child(Box::new(branch));

        // Viewport example
        let viewport = Viewport::new(140);
        gallery_content.add_child(Box::new(viewport));

        gallery_content.set_rect(0, 0, 340, 800);
        split.borrow_mut().set_first(Box::new(gallery_content));

        // Right: Preview control
        let preview1 = Preview::new(Rc::clone(&self.state));
        let (_preview1_handle, preview1_box) = HandleControl::wrap(preview1);
        split.borrow_mut().set_second(preview1_box);

        split.borrow_mut().set_rect(0, 0, 1060, 660);

        // Assemble workspace root
        let mut workspace = StackPanel::new();
        workspace.direction = StackDirection::Vertical;
        workspace.spacing = 12;
        workspace.add_child(Box::new(toolbar));
        workspace.add_child(Box::new(note));
        workspace.add_child(Box::new(SplitPanelHandle(Rc::clone(&self.split_panel))));
        workspace.add_child(status_box);
        workspace.set_rect(0, 0, 1100, 760);
        main_host.set_root(Box::new(workspace));

        // ==================================================================
        // Controls Gallery window
        // ==================================================================
        let (controls_window, controls_host) =
            self.create_window("LWSUI / Controls Gallery - resizable");
        self.setup_canvas(&controls_window, &controls_host);

        // Menu bar — flat items matching C++ Showcase commands
        let mut menu_bar = MenuBar::new();
        menu_bar.set_item_width(120);

        let state_sc = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_circles = MenuItem::new("Scene: Circles");
        mi_circles.on_click(move || {
            state_sc.borrow_mut().scene = "Circles".to_string();
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_circles);

        let state_st = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_tiles = MenuItem::new("Scene: Tiles");
        mi_tiles.on_click(move || {
            state_st.borrow_mut().scene = "Tiles".to_string();
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_tiles);

        let state_rv = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_reset = MenuItem::new("Reset values");
        mi_reset.on_click(move || {
            // Cancel drafts before publishing the reset snapshot (matches C++ Finish(EditPhase::Cancel)).
            if let (Some(c), Some(p)) = (hosts.get(1), hosts.get(3)) && (!c.finish(lws_ui::host::EditPhase::Cancel) || !p.finish(lws_ui::host::EditPhase::Cancel)) {
                return;
            }
            let mut st = state_rv.borrow_mut();
            st.title = "A connected showcase".to_string();
            st.scene = "Circles".to_string();
            st.quality = "Balanced".to_string();
            st.file.clear();
            st.notes = "Scene notes\nEnter adds a line. Ctrl+Enter commits; Escape restores the draft.\n\nResize this gallery to see wrapping, or add more lines to scroll."
                .to_string();
            st.opacity = 0.85;
            st.scale = 1.0;
            st.count = 5;
            st.enabled = true;
            st.color = Color::new(0x66, 0xb7, 0xff, 255);
            drop(st);
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_reset);

        let mi_sep = MenuItem::separator();
        menu_bar.add_item(mi_sep);

        let _state_wg = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_w_gallery = MenuItem::new("Controls Gallery");
        mi_w_gallery.on_click(move || {
            if let Some(g) = hosts.get(1) {
                g.window().borrow().set_visible(true).ok();
                let _ = g.window().borrow().request_activation();
            }
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_w_gallery);

        let _state_wm = Rc::clone(&self.state);
        let hosts_m = self.hosts.clone();
        let mut mi_w_menu = MenuItem::new("Menu Gallery");
        mi_w_menu.on_click(move || {
            if let Some(m) = hosts_m.first() {
                m.window().borrow().set_visible(true).ok();
                let _ = m.window().borrow().request_activation();
            }
            refresh_hosts(&hosts_m);
        });
        menu_bar.add_item(mi_w_menu);

        let _state_we = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_w_events = MenuItem::new("Events");
        mi_w_events.on_click(move || {
            if let Some(e) = hosts.get(2) {
                e.window().borrow().set_visible(true).ok();
                let _ = e.window().borrow().request_activation();
            }
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_w_events);

        let _state_wr = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let split_panel = Rc::clone(&self.split_panel);
        let mut mi_w_reset_layout = MenuItem::new("Reset layout");
        mi_w_reset_layout.on_click(move || {
            split_panel.borrow_mut().reset();
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_w_reset_layout);

        let state_wl = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_w_live = MenuItem::new("Live resize redraw");
        mi_w_live.on_click(move || {
            let mut st = state_wl.borrow_mut();
            st.live_resize = !st.live_resize;
            let lr = st.live_resize;
            drop(st);
            for h in &hosts {
                h.set_redraw_on_resize(lr);
            }
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_w_live);

        let state_td = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_theme_dark = MenuItem::new("Theme: Dark");
        mi_theme_dark.set_checked(self.state.borrow().theme == ThemePreset::Dark);
        mi_theme_dark.on_click(move || {
            let mut st = state_td.borrow_mut();
            st.theme = ThemePreset::Dark;
            drop(st);
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_theme_dark);

        let state_tl = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_theme_light = MenuItem::new("Theme: Light");
        mi_theme_light.set_checked(self.state.borrow().theme == ThemePreset::Light);
        mi_theme_light.on_click(move || {
            let mut st = state_tl.borrow_mut();
            st.theme = ThemePreset::Light;
            drop(st);
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_theme_light);

        let state_tw = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_theme_warm = MenuItem::new("Theme: Warm");
        mi_theme_warm.set_checked(self.state.borrow().theme == ThemePreset::Warm);
        mi_theme_warm.on_click(move || {
            let mut st = state_tw.borrow_mut();
            st.theme = ThemePreset::Warm;
            drop(st);
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_theme_warm);

        let state_ha = Rc::clone(&self.state);
        let hosts = self.hosts.clone();
        let mut mi_about = MenuItem::new("About this showcase");
        mi_about.on_click(move || {
            let mut st = state_ha.borrow_mut();
            st.title = "LWSUI: native panes, shared controls, independent hosts".to_string();
            drop(st);
            refresh_hosts(&hosts);
        });
        menu_bar.add_item(mi_about);

        menu_bar.set_rect(0, 0, 560, 24);

        // Controls stack
        let mut controls_stack = StackPanel::new();
        controls_stack.direction = StackDirection::Vertical;
        controls_stack.spacing = 12;
        controls_stack.add_child(Box::new(menu_bar));

        let c_title = Label::new("Controls Gallery");
        controls_stack.add_child(Box::new(c_title));

        // --- Section 01: Text and actions ---
        let mut text_card = Panel::new();
        text_card.set_background(Color::new(245, 245, 245, 255));
        text_card.set_border(Color::new(200, 200, 200, 255), 1);
        let text_lbl = Label::new("01 / Text and actions");
        text_card.add_child(Box::new(text_lbl));

        // Label example
        let mut lbl_card = Panel::new();
        lbl_card.set_background(Color::new(255, 255, 255, 255));
        let ex_lbl = Label::new(
            "Label: resize this gallery to see a long explanation wrap without creating another native window.",
        );
        lbl_card.add_child(Box::new(ex_lbl));
        text_card.add_child(Box::new(lbl_card));

        // TextBox title
        let state_t = Rc::clone(&self.state);
        let ev_t = Rc::clone(&self.events);
        let hosts_t = self.hosts.clone();
        let mut title_box = TextBox::with_text("A connected showcase");
        title_box.placeholder = "Enter a preview title".to_string();
        title_box.on_edit = Some(Box::new(move |value, phase| {
            {
                let mut st_ref = state_t.borrow_mut();
                let valid = value.len() <= 80;
                if valid {
                    st_ref.title = value.to_string();
                }
            }
            refresh_hosts(&hosts_t);
            (*ev_t.borrow()).set_text(if phase == EditPhase::Preview {
                "Title edit preview"
            } else {
                "Title edit finished"
            });
        }));
        text_card.add_child(Box::new(title_box));

        // TextBox notes (multiline)
        let state_n = Rc::clone(&self.state);
        let ev_n = Rc::clone(&self.events);
        let hosts_n = self.hosts.clone();
        let mut notes_box = TextBox::with_text(
            "Scene notes\nEnter adds a line. Ctrl+Enter commits; Escape restores the draft.\n\nResize this gallery to see wrapping, or add more lines to scroll.",
        );
        notes_box.multiline = true;
        notes_box.placeholder = "Add notes about this scene...".to_string();
        notes_box.on_edit = Some(Box::new(move |value, phase| {
            {
                let mut st_ref = state_n.borrow_mut();
                st_ref.notes = value.to_string();
            }
            refresh_hosts(&hosts_n);
            (*ev_n.borrow()).set_text(if phase == EditPhase::Preview {
                "Notes preview"
            } else {
                "Notes committed"
            });
        }));
        text_card.add_child(Box::new(notes_box));

        // TextBox read-only
        let mut readonly = TextBox::with_text("Select and copy this explanation.");
        readonly.set_read_only(true);
        text_card.add_child(Box::new(readonly));

        // TextBox borderless
        let mut borderless =
            TextBox::with_text("Editable text without the usual field surface or frame.");
        borderless.set_borderless(true);
        text_card.add_child(Box::new(borderless));

        // CheckBox enabled
        let state_e = Rc::clone(&self.state);
        let ev_e = Rc::clone(&self.events);
        let hosts_e = self.hosts.clone();
        let mut enabled_box = CheckBox::new("Enable preview colors");
        enabled_box.set_checked(true);
        {
            let st = Rc::clone(&state_e);
            let ev = Rc::clone(&ev_e);
            let hosts = hosts_e.clone();
            enabled_box.on_toggle(move |value| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.enabled = value;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text("Enabled state changed");
            });
            enabled_box.set_context_menu_provider(move || {
                vec![lws_ui::menu::MenuItem::new(1, "Reset enabled")]
            });
        }
        text_card.add_child(Box::new(enabled_box));

        // RadioButton standalone pair (Circles/Tiles)
        let _circle_radio = self.circle_radio.clone();
        let _tile_radio = self.tile_radio.clone();
        let state_r = Rc::clone(&self.state);
        let ev_r = Rc::clone(&self.events);
        let hosts_r = self.hosts.clone();
        let mut radios_panel = Panel::new();
        radios_panel.set_background(Color::new(255, 255, 255, 255));
        let radio_lbl = Label::new("RadioButton / Standalone pair");
        radios_panel.add_child(Box::new(radio_lbl));

        let mut circles_rb = RadioButton::new("Circles", "scene");
        circles_rb.set_selected(true);
        {
            let st = Rc::clone(&state_r);
            let ev = Rc::clone(&ev_r);
            let hosts = hosts_r.clone();
            circles_rb.on_select(move |on| {
                if on {
                    {
                        let mut st_ref = st.borrow_mut();
                        st_ref.scene = "Circles".to_string();
                    }
                    refresh_hosts(&hosts);
                    (*ev.borrow()).set_text("Circles");
                }
            });
        }
        radios_panel.add_child(Box::new(circles_rb));

        let mut tiles_rb = RadioButton::new("Tiles", "scene");
        {
            let st = Rc::clone(&state_r);
            let ev = Rc::clone(&ev_r);
            let hosts = hosts_r.clone();
            tiles_rb.on_select(move |on| {
                if on {
                    {
                        let mut st_ref = st.borrow_mut();
                        st_ref.scene = "Tiles".to_string();
                    }
                    refresh_hosts(&hosts);
                    (*ev.borrow()).set_text("Tiles");
                }
            });
        }
        radios_panel.add_child(Box::new(tiles_rb));
        radios_panel.set_rect(0, 0, 200, 80);
        text_card.add_child(Box::new(radios_panel));

        // Button reset values
        let state_rb = Rc::clone(&self.state);
        let ev_rb = Rc::clone(&self.events);
        let hosts_rb = self.hosts.clone();
        let mut reset_btn = lws_ui::control::Button::new("Reset values");
        reset_btn.focus_loss_phase = lws_ui::control::EditPhase::Cancel;
        reset_btn.on_click(move || {
            state_rb.borrow_mut().title = "A connected showcase".to_string();
            state_rb.borrow_mut().scene = "Circles".to_string();
            state_rb.borrow_mut().quality = "Balanced".to_string();
            state_rb.borrow_mut().file.clear();
            state_rb.borrow_mut().notes = "Scene notes\nEnter adds a line. Ctrl+Enter commits; Escape restores the draft.\n\nResize this gallery to see wrapping, or add more lines to scroll."
                .to_string();
            state_rb.borrow_mut().opacity = 0.85;
            state_rb.borrow_mut().scale = 1.0;
            state_rb.borrow_mut().count = 5;
            state_rb.borrow_mut().enabled = true;
            state_rb.borrow_mut().color = Color::new(0x66, 0xb7, 0xff, 255);
            refresh_hosts(&hosts_rb);
            (*ev_rb.borrow()).set_text("Reset values");
        });
        text_card.add_child(Box::new(reset_btn));

        // Flat button (Tiles)
        let state_fb = Rc::clone(&self.state);
        let ev_fb = Rc::clone(&self.events);
        let hosts_fb = self.hosts.clone();
        let mut flat_btn = lws_ui::control::Button::new("Flat: show Tiles");
        flat_btn.on_click(move || {
            state_fb.borrow_mut().scene = "Tiles".to_string();
            refresh_hosts(&hosts_fb);
            (*ev_fb.borrow()).set_text("Tiles");
        });
        text_card.add_child(Box::new(flat_btn));

        // Disabled button
        let mut disabled_btn = lws_ui::control::Button::new("Disabled");
        disabled_btn.set_enabled(false);
        text_card.add_child(Box::new(disabled_btn));

        text_card.set_rect(0, 0, 560, 400);
        controls_stack.add_child(Box::new(text_card));

        // --- Section 03: Choices ---
        let mut choice_card = Panel::new();
        choice_card.set_background(Color::new(245, 245, 245, 255));
        choice_card.set_border(Color::new(200, 200, 200, 255), 1);
        let choice_lbl = Label::new("03 / Choices");
        choice_card.add_child(Box::new(choice_lbl));

        // RadioGroup quality
        let _quality_rg = self.quality_rg.clone();
        let state_q = Rc::clone(&self.state);
        let ev_q = Rc::clone(&self.events);
        let hosts_q = self.hosts.clone();
        let mut quality_group = RadioGroup::new();
        quality_group.add_item(Choice::new("Fast", "Fast"));
        quality_group.add_item(Choice::new("Balanced", "Balanced"));
        quality_group.add_item(Choice::new("High", "High"));
        quality_group.set_value("Balanced");
        {
            let st = Rc::clone(&state_q);
            let ev = Rc::clone(&ev_q);
            let hosts = hosts_q.clone();
            quality_group.on_change(move |value| {
                let q = value;
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.quality = q.to_string();
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("Quality: {}", q));
            });
        }
        choice_card.add_child(Box::new(quality_group));

        // ComboBox scene
        let _scene_cb = self.scene_cb.clone();
        let state_s = Rc::clone(&self.state);
        let ev_s = Rc::clone(&self.events);
        let hosts_s = self.hosts.clone();
        let mut scene_box = ComboBox::new(vec![
            ComboChoice::new("Circles", "Circles"),
            ComboChoice::new("Tiles", "Tiles"),
        ]);
        scene_box.set_value("Circles");
        {
            let st = Rc::clone(&state_s);
            let ev = Rc::clone(&ev_s);
            let hosts = hosts_s.clone();
            scene_box.on_change(move |value| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.scene = value.to_string();
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(value);
            });
        }
        choice_card.add_child(Box::new(scene_box));

        choice_card.set_rect(0, 0, 560, 160);
        controls_stack.add_child(Box::new(choice_card));

        // --- Section 04: Numbers, sliders, scrolling ---
        let mut num_card = Panel::new();
        num_card.set_background(Color::new(245, 245, 245, 255));
        num_card.set_border(Color::new(200, 200, 200, 255), 1);
        let num_lbl = Label::new("04 / Numbers, sliders, and scrolling");
        num_card.add_child(Box::new(num_lbl));

        // NumericEdit count
        let _count_ne = self.count_ne.clone();
        let state_c = Rc::clone(&self.state);
        let ev_c = Rc::clone(&self.events);
        let hosts_c = self.hosts.clone();
        let mut count_edit = NumericEdit::new(NumericSpec::new(1, 12, 1));
        count_edit.set_value(5);
        {
            let st = Rc::clone(&state_c);
            let ev = Rc::clone(&ev_c);
            let hosts = hosts_c.clone();
            *count_edit.on_edit() = Some(Box::new(move |value, _phase| {
                if let Ok(v) = value.parse::<i64>() {
                    let mut st_ref = st.borrow_mut();
                    st_ref.count = v;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("Count: {}", value));
            }));
        }
        num_card.add_child(Box::new(count_edit));

        // NumericEdit scale
        let _scale_ne = self.scale_ne.clone();
        let state_sc = Rc::clone(&self.state);
        let ev_sc = Rc::clone(&self.events);
        let hosts_sc = self.hosts.clone();
        let mut scale_edit = NumericEdit::new(NumericSpec::new(0.5, 2.0, 0.1));
        scale_edit.set_value(1.0);
        {
            let st = Rc::clone(&state_sc);
            let ev = Rc::clone(&ev_sc);
            let hosts = hosts_sc.clone();
            *scale_edit.on_edit() = Some(Box::new(move |value, _phase| {
                if let Ok(v) = value.parse::<f64>() {
                    let mut st_ref = st.borrow_mut();
                    st_ref.scale = v;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("Scale: {}", value));
            }));
        }
        num_card.add_child(Box::new(scale_edit));

        // Slider opacity (outline)
        let _opacity_sld = self.opacity_sld.clone();
        let state_o = Rc::clone(&self.state);
        let ev_o = Rc::clone(&self.events);
        let hosts_o = self.hosts.clone();
        let mut opacity_slider = Slider::new(0.0, 1.0, 0.85);
        {
            let st = Rc::clone(&state_o);
            let ev = Rc::clone(&ev_o);
            let hosts = hosts_o.clone();
            opacity_slider.on_value_changed = Some(Box::new(move |value| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.opacity = value;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("Opacity: {:.2}", value));
            }));
        }
        num_card.add_child(Box::new(opacity_slider));

        // Slider filled
        let _filled_sld = self.filled_sld.clone();
        let state_f = Rc::clone(&self.state);
        let ev_f = Rc::clone(&self.events);
        let hosts_f = self.hosts.clone();
        let mut filled_slider = Slider::new(0.0, 1.0, 0.85);
        {
            let st = Rc::clone(&state_f);
            let ev = Rc::clone(&ev_f);
            let hosts = hosts_f.clone();
            filled_slider.on_value_changed = Some(Box::new(move |value| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.opacity = value;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("Filled opacity: {:.2}", value));
            }));
        }
        num_card.add_child(Box::new(filled_slider));

        // ScrollBar
        let mut scroll_card = Panel::new();
        scroll_card.set_background(Color::new(255, 255, 255, 255));
        let scroll_lbl = Label::new("ScrollBar / Standalone");
        scroll_card.add_child(Box::new(scroll_lbl));
        let state_sb = Rc::clone(&self.state);
        let ev_sb = Rc::clone(&self.events);
        let hosts_sb = self.hosts.clone();
        let mut scrollbar = ScrollBar::new();
        scrollbar.on_edit(move |ratio, phase| {
            {
                let mut st_ref = state_sb.borrow_mut();
                st_ref.opacity = ratio;
            }
            refresh_hosts(&hosts_sb);
            (*ev_sb.borrow()).set_text(&format!(
                "ScrollBar: {:.0}% ({})",
                ratio * 100.0,
                if phase == lws_ui::control::EditPhase::Preview {
                    "preview"
                } else {
                    "commit"
                }
            ));
        });
        scroll_card.add_child(Box::new(scrollbar));
        num_card.add_child(Box::new(scroll_card));

        num_card.set_rect(0, 0, 560, 340);
        controls_stack.add_child(Box::new(num_card));

        // ScrollView with overlay scrollbar
        let mut scroll_view_card = Panel::new();
        scroll_view_card.set_background(Color::new(245, 245, 245, 255));
        scroll_view_card.set_border(Color::new(200, 200, 200, 255), 1);
        let sv_lbl = Label::new("ScrollView / Overlay scrollbar");
        scroll_view_card.add_child(Box::new(sv_lbl));

        let mut scroll_view = ScrollView::new();
        scroll_view.overlay_scroll_bar = true;
        let mut inner_stack = lws_ui::stack_panel::StackPanel::new();
        inner_stack.direction = lws_ui::stack_panel::StackDirection::Vertical;
        inner_stack.spacing = 4;
        for i in 1..=16 {
            let row = Label::new(&format!("Nested scroll row {}", i));
            inner_stack.add_child(Box::new(row));
        }
        scroll_view.set_content(Box::new(inner_stack));
        scroll_view_card.add_child(Box::new(scroll_view));

        scroll_view_card.set_rect(0, 0, 560, 180);
        controls_stack.add_child(Box::new(scroll_view_card));

        // --- Section 05: Color and files ---
        let mut color_card = Panel::new();
        color_card.set_background(Color::new(245, 245, 245, 255));
        color_card.set_border(Color::new(200, 200, 200, 255), 1);
        let color_lbl = Label::new("05 / Color and files");
        color_card.add_child(Box::new(color_lbl));

        // ColorSwatch
        let state_cs = Rc::clone(&self.state);
        let ev_cs = Rc::clone(&self.events);
        let hosts_cs = self.hosts.clone();
        let mut swatch = ColorSwatch::new(Color::new(0x66, 0xb7, 0xff, 255));
        {
            let st = Rc::clone(&state_cs);
            let ev = Rc::clone(&ev_cs);
            let hosts = hosts_cs.clone();
            swatch.on_color_changed(move |color| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.color = color;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text("Swatch: amber");
            });
        }
        color_card.add_child(Box::new(swatch));

        // ColorPicker
        let _color_picker = self.color_picker.clone();
        let state_cp = Rc::clone(&self.state);
        let ev_cp = Rc::clone(&self.events);
        let hosts_cp = self.hosts.clone();
        let mut picker = ColorPicker::new(Color::new(0x66, 0xb7, 0xff, 255));
        {
            let st = Rc::clone(&state_cp);
            let ev = Rc::clone(&ev_cp);
            let hosts = hosts_cp.clone();
            picker.on_color_changed = Some(Box::new(move |color| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.color = color;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text("Color changed");
            }));
        }
        color_card.add_child(Box::new(picker));

        // FilePicker
        let _file_fp = self.file_fp.clone();
        let state_fp = Rc::clone(&self.state);
        let ev_fp = Rc::clone(&self.events);
        let hosts_fp = self.hosts.clone();
        let mut file_picker = FilePicker::new("");
        {
            let st = Rc::clone(&state_fp);
            let ev = Rc::clone(&ev_fp);
            let hosts = hosts_fp.clone();
            file_picker.on_path_changed = Some(Box::new(move |path| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.file = path.clone();
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("File: {}", path));
            }));
        }
        color_card.add_child(Box::new(file_picker));

        color_card.set_rect(0, 0, 560, 160);
        controls_stack.add_child(Box::new(color_card));

        controls_stack.set_rect(0, 0, 560, 1600);
        controls_host.set_root(Box::new(controls_stack));

        // ==================================================================
        // Events window
        // ==================================================================
        let (events_window, events_host) = self.create_window("LWSUI / Events");
        self.setup_canvas(&events_window, &events_host);

        let mut events_panel = Panel::new();
        events_panel.set_background(Color::new(255, 255, 255, 255));

        let events_lbl = Label::new("Events / latest 200");
        events_panel.add_child(Box::new(events_lbl));

        // Clear log button
        let ev_clear = Rc::clone(&self.events);
        let state_clear = Rc::clone(&self.state);
        let hosts_clear = self.hosts.clone();
        let mut clear_btn = lws_ui::control::Button::new("Clear log");
        clear_btn.on_click(move || {
            state_clear.borrow_mut().event_log.clear();
            refresh_hosts(&hosts_clear);
            (*ev_clear.borrow()).set_text("");
        });
        events_panel.add_child(Box::new(clear_btn));

        let events_log = (*self.events.borrow()).clone();
        events_panel.add_child(Box::new(events_log));

        events_panel.set_rect(0, 0, 540, 400);
        events_host.set_root(Box::new(events_panel));

        // ==================================================================
        // Preview window
        // ==================================================================
        let (preview_window, preview_host) = self.create_window("Live Preview");
        self.setup_canvas(&preview_window, &preview_host);

        let preview2 = Preview::new(Rc::clone(&self.state));
        let (_preview2_handle, preview2_box) = HandleControl::wrap(preview2);

        // QuickControls below preview
        let mut quick = QuickControls::new();
        let mut q_enabled = CheckBox::new("Enabled");
        q_enabled.set_checked(true);
        let state_qe = Rc::clone(&self.state);
        let ev_qe = Rc::clone(&self.events);
        let hosts_qe = self.hosts.clone();
        q_enabled.on_toggle(move |value| {
            {
                let mut st_ref = state_qe.borrow_mut();
                st_ref.enabled = value;
            }
            refresh_hosts(&hosts_qe);
            (*ev_qe.borrow()).set_text(if value {
                "Quick Controls: enabled"
            } else {
                "Quick Controls: disabled"
            });
        });
        quick.add_child(Box::new(q_enabled));

        let q_label = Label::new("Opacity");
        quick.add_child(Box::new(q_label));

        let mut q_opacity = Slider::new(0.0, 1.0, 0.85);
        let state_qo = Rc::clone(&self.state);
        let ev_qo = Rc::clone(&self.events);
        let hosts_qo = self.hosts.clone();
        {
            let st = Rc::clone(&state_qo);
            let ev = Rc::clone(&ev_qo);
            let hosts = hosts_qo.clone();
            q_opacity.on_value_changed = Some(Box::new(move |value| {
                {
                    let mut st_ref = st.borrow_mut();
                    st_ref.opacity = value;
                }
                refresh_hosts(&hosts);
                (*ev.borrow()).set_text(&format!("Opacity changed: {:.2}", value));
            }));
        }
        quick.add_child(Box::new(q_opacity));

        let mut q_reset = lws_ui::control::Button::new("Reset values");
        let state_qr = Rc::clone(&self.state);
        let ev_qr = Rc::clone(&self.events);
        let hosts_qr = self.hosts.clone();
        q_reset.on_click(move || {
            {
                let mut st_ref = state_qr.borrow_mut();
                st_ref.title = "A connected showcase".to_string();
                st_ref.scene = "Circles".to_string();
                st_ref.quality = "Balanced".to_string();
                st_ref.file.clear();
                st_ref.notes = "Scene notes\nEnter adds a line. Ctrl+Enter commits; Escape restores the draft.\n\nResize this gallery to see wrapping, or add more lines to scroll."
                    .to_string();
                st_ref.opacity = 0.85;
                st_ref.scale = 1.0;
                st_ref.count = 5;
                st_ref.enabled = true;
                st_ref.color = Color::new(0x66, 0xb7, 0xff, 255);
            }
            refresh_hosts(&hosts_qr);
            (*ev_qr.borrow()).set_text("Reset values");
        });
        quick.add_child(Box::new(q_reset));

        // Details label
        let details_text = self.state.borrow().details_text();
        let details_label = Label::new(&details_text);

        // Inspector label
        let summary = self.state.borrow().summary();
        let inspector_text = "Spans Drawing + Details.\n\n".to_owned() + &summary;
        let inspector = Label::new(&inspector_text);

        // Activity label
        let activity = Label::new("No commands yet.\nTry Quick Controls.");

        // SplitPreview: drawing | details
        let mut split_preview = SplitPreview::new(preview2_box, Box::new(details_label));
        split_preview.set_rect(0, 0, 500, 580);
        let _side_by_side = split_preview.prefers_side_by_side();
        split_preview.set_side_by_side(_side_by_side);
        let _divider_parent = split_preview.divider(0).parent();

        let mut preview_stack = StackPanel::new();
        preview_stack.direction = StackDirection::Vertical;
        preview_stack.spacing = 8;
        preview_stack.add_child(Box::new(split_preview));
        preview_stack.add_child(Box::new(quick));
        preview_stack.add_child(Box::new(inspector));
        preview_stack.add_child(Box::new(activity));
        preview_stack.set_rect(0, 0, 500, 580);

        preview_host.set_root(Box::new(preview_stack));

        // ==================================================================
        // Fixed window — "Fixed Sample" {240, 160}
        // ==================================================================
        let (fixed_window, fixed_host) = self.create_window("Fixed Sample");
        self.setup_canvas(&fixed_window, &fixed_host);

        let mut fixed_panel = Panel::new();
        fixed_panel.set_background(Color::new(255, 255, 255, 255));
        fixed_panel.set_border(Color::new(200, 200, 200, 255), 1);

        let swatch_lbl = Label::new("Color");
        fixed_panel.add_child(Box::new(swatch_lbl));
        fixed_panel.add_child(Box::new(ColorSwatch::new(Color::new(
            0x66, 0xb7, 0xff, 255,
        ))));

        let mut btn_show = lws_ui::control::Button::new("Show Controls");
        let ev_fs = Rc::clone(&self.events);
        let hosts_fs = self.hosts.clone();
        btn_show.on_click(move || {
            refresh_hosts(&hosts_fs);
            (*ev_fs.borrow()).set_text("Controls Gallery");
        });
        fixed_panel.add_child(Box::new(btn_show));

        let fixed_lbl = Label::new("Child\n240 x 160. Fixed size.");
        fixed_panel.add_child(Box::new(fixed_lbl));

        fixed_panel.set_rect(0, 0, 240, 160);
        fixed_host.set_root(Box::new(fixed_panel));

        // ==================================================================
        // Gallery window — "Container Gallery" {360, 380}
        // ==================================================================
        let (gallery_window, gallery_host) = self.create_window("Container Gallery");
        self.setup_canvas(&gallery_window, &gallery_host);

        let mut gallery_content = StackPanel::new();
        gallery_content.direction = StackDirection::Vertical;
        gallery_content.spacing = 12;

        let gallery_title = Label::new("Container Gallery");
        gallery_content.add_child(Box::new(gallery_title));

        let gallery_desc = Label::new(
            "One native child window, many ordinary controls. These nested containers share this pane's native surface.",
        );
        gallery_content.add_child(Box::new(gallery_desc));

        // Panel example
        let mut panel = Panel::new();
        panel.set_background(Color::new(245, 245, 245, 255));
        panel.set_border(Color::new(200, 200, 200, 255), 1);
        let panel_lbl = Label::new("Panel — bordered background container");
        panel.add_child(Box::new(panel_lbl));
        gallery_content.add_child(Box::new(panel));

        // GlyphButton example
        let glyph = GlyphButton::new(Glyph::DoubleChevronUp);
        gallery_content.add_child(Box::new(glyph));

        // Image example with bitmap
        let mut img = Image::new();
        img.set_bitmap(lws_core::bitmap::BitmapBuffer::new(
            vec![
                40, 140, 230, 255, 230, 140, 40, 255, 230, 140, 40, 255, 40, 140, 230, 255,
            ],
            2,
            2,
            8,
        ));
        gallery_content.add_child(Box::new(img));

        // Grid example
        let mut grid = GridView::new();
        grid.add_column("Layout");
        grid.add_column("Description");
        grid.add_row();
        grid.set_cell_value(0, 0, "Fixed + flexible");
        grid.add_row();
        grid.set_cell_value(1, 0, "Watch expand");
        gallery_content.add_child(Box::new(grid));

        // TreeView example
        let mut tree_root = lws_ui::tree_view::TreeNode::new("Container anatomy");
        tree_root.add_child(lws_ui::tree_view::TreeNode::new("Windows"));
        tree_root.add_child(lws_ui::tree_view::TreeNode::new("Nested StackPanel"));
        let tree = TreeView::new(tree_root);
        gallery_content.add_child(Box::new(tree));

        // TreeView Branch / Row example
        let mut branch = lws_ui::tree_view::Branch::new("Container anatomy");
        branch
            .content_mut()
            .add_child(Box::new(lws_ui::tree_view::Row::new(
                Box::new(Label::new("Windows")),
                Box::new(Label::new("1")),
            )));
        let ev_br = Rc::clone(&self.events);
        let hosts_br = self.hosts.clone();
        branch.on_expanded(move |on| {
            (*ev_br.borrow()).set_text(if on {
                "Branch expanded"
            } else {
                "Branch collapsed"
            });
            refresh_hosts(&hosts_br);
        });
        gallery_content.add_child(Box::new(branch));

        // Viewport example
        let viewport = Viewport::new(140);
        gallery_content.add_child(Box::new(viewport));

        gallery_content.set_rect(0, 0, 340, 800);
        gallery_host.set_root(Box::new(gallery_content));

        // ==================================================================
        // Initial render + message loop
        // ==================================================================
        self.sync_controls();
        main_host.update();
        controls_host.update();
        events_host.update();
        preview_host.update();
        fixed_host.update();
        gallery_host.update();

        // Run message loop until quit
        loop {
            match self.context.borrow().run_message_loop() {
                lws_platform::backend::LoopResult::Quit => break,
                lws_platform::backend::LoopResult::Failed => {
                    eprintln!("Message loop failed");
                    return;
                }
                lws_platform::backend::LoopResult::Continue => {}
            }
        }

        // Cleanup
        for window in &self.windows {
            if window.borrow().destroy().is_err() {
                eprintln!("Failed to destroy window");
            }
        }
        if self.context.borrow().shutdown().is_err() {
            eprintln!("Failed to shutdown platform context");
        }

        println!("LWSUI Demo exited cleanly.");
    }
}

fn main() {
    let app = App::new();
    app.run();
}

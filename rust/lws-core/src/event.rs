//! Portable event types: `AnyEvent` and `EventResponse`.
//!
//! Mirrors the C++ `LWS::AnyEvent` variant and `LWS::EventResponse` enum.
//! No backend dependency.

use std::path::PathBuf;

use crate::input::{KeyCode, MouseButton};
use crate::window_show_state::WindowShowState;
use crate::window_types::{ClientAreaMetrics, Point};

/// A portable window event delivered to listeners.
///
/// Mirrors the C++ `LWS::AnyEvent` std::variant.
#[derive(Debug, Clone, PartialEq)]
pub enum AnyEvent {
    /// Published paired logical/pixel client-area size update.
    ClientAreaSizeChanged(ClientAreaSizeChanged),
    /// Window moved to a new position.
    Move(Move),
    /// Window close requested by the user or system.
    CloseRequested(CloseRequested),
    /// Non-cancellable cleanup notification. `native_resources_available` is false when
    /// the backend is already lost.
    WindowDestroying(WindowDestroying),
    /// Window has been destroyed.
    WindowDestroyed(WindowDestroyed),
    /// Popup dismissed by the compositor/platform (Wayland popup_done).
    PopupDismissed(PopupDismissed),
    /// Keyboard focus gained.
    FocusGained(FocusGained),
    /// Keyboard focus lost.
    FocusLost(FocusLost),
    /// Show state changed (restored/minimized/maximized/fullscreen).
    ShowStateChanged(ShowStateChanged),
    /// Key pressed.
    KeyDown(KeyDown),
    /// Key released.
    KeyUp(KeyUp),
    /// Mouse moved.
    MouseMove(MouseMove),
    /// Mouse button pressed or released.
    MouseButton(MouseButtonEvent),
    /// Mouse wheel scrolled.
    MouseWheel(MouseWheel),
    /// Paint damage reported.
    Paint(Paint),
    /// Drag-and-drop file dropped on the window.
    DragDropFile(DragDropFile),
    /// Committed UTF-8 text input.
    TextInput(TextInput),
    /// Mouse left the client area.
    MouseLeave(MouseLeave),
    /// Mouse capture lost.
    MouseCaptureLost(MouseCaptureLost),
    /// Snapping role or attachment state changed.
    SnappingStateChanged(SnappingStateChanged),
}

/// Published paired logical/pixel update.
#[derive(Debug, Clone, PartialEq)]
pub struct ClientAreaSizeChanged {
    pub size: ClientAreaMetrics,
}

/// Window moved.
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    pub new_position: Point,
}

/// Window close requested.
#[derive(Debug, Clone, PartialEq)]
pub struct CloseRequested;

/// Cleanup notification.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowDestroying {
    pub native_resources_available: bool,
}

/// Window destroyed.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowDestroyed;

/// Popup dismissed by platform.
#[derive(Debug, Clone, PartialEq)]
pub struct PopupDismissed;

/// Focus gained.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusGained;

/// Focus lost.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusLost;

/// Show state changed.
#[derive(Debug, Clone, PartialEq)]
pub struct ShowStateChanged {
    pub state: WindowShowState,
}

/// Key down.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyDown {
    pub key: KeyCode,
    pub repeat: bool,
}

/// Key up.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyUp {
    pub key: KeyCode,
}

/// Mouse move.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseMove {
    pub position: Point,
    pub delta: Point,
}

/// Mouse button event.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseButtonEvent {
    pub button: MouseButton,
    pub pressed: bool,
    pub position: Point,
    pub click_count: u32,
}

/// Mouse wheel.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseWheel {
    pub delta: i32,
    pub position: Point,
}

/// Paint event.
#[derive(Debug, Clone, PartialEq)]
pub struct Paint;

/// Drag-and-drop file.
#[derive(Debug, Clone, PartialEq)]
pub struct DragDropFile {
    pub file_name: PathBuf,
}

/// Committed text input.
#[derive(Debug, Clone, PartialEq)]
pub struct TextInput {
    pub text: String,
}

/// Mouse leave.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseLeave;

/// Mouse capture lost.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseCaptureLost;

/// Snapping state changed.
#[derive(Debug, Clone, PartialEq)]
pub struct SnappingStateChanged;
/// Listener response to an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResponse {
    Unhandled,
    Handled,
}

/// Callback type for event listeners.
pub type EventCallback = Box<dyn FnMut(&AnyEvent) -> EventResponse>;

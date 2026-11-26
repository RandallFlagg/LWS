//! Window configuration with C++-matching defaults.

use crate::enums::{
    ClientSizeLimits, PopupPlacement, WindowSnappingMode, WindowSnappingRole, WindowStyleFlags,
};
use crate::window_show_state::WindowShowState;
use crate::window_types::{LogicalSize, Point};

/// Configuration for creating a window.
///
/// Defaults match the C++ `LWS::WindowConfig`.
#[derive(Debug, Clone)]
pub struct WindowConfig {
    /// Popup windows require a created parent; child windows use the parent's coordinate space.
    pub parent: Option<*mut std::ffi::c_void>,
    /// An owned top-level stays above this top-level owner without becoming globally topmost.
    pub owner: Option<*mut std::ffi::c_void>,
    /// While visible, block owner interaction.
    pub modal: bool,
    /// Window title.
    pub title: String,
    /// Initial position in logical units.
    pub position: Option<Point>,
    /// Initial drawable client-area size in logical units.
    pub client_size: LogicalSize,
    /// Window style flags.
    pub styles: WindowStyleFlags,
    /// Initial show state.
    pub show_state: WindowShowState,
    /// Background color.
    pub background_color: crate::bitmap::Color,
    /// Whether the window is initially visible.
    pub visible: bool,
    /// Whether to erase the background.
    pub erase_background: bool,
    /// Whether the window is always on top.
    pub always_on_top: bool,
    /// Whether the window is transparent.
    pub transparent: bool,
    /// Whether drag and drop is enabled.
    pub drag_and_drop_enabled: bool,
    /// Application-specified client-area resize limits.
    pub client_size_limits: ClientSizeLimits,
    /// Popup placement; requires `parent`.
    pub popup_placement: Option<PopupPlacement>,
    /// Snapping mode (Win32 top-level only).
    pub snapping_mode: WindowSnappingMode,
    /// Snapping role (Win32 top-level only).
    pub snapping_role: WindowSnappingRole,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            parent: None,
            owner: None,
            modal: false,
            title: String::new(),
            position: None,
            client_size: LogicalSize::new(800, 600),
            styles: WindowStyleFlags::empty(),
            show_state: WindowShowState::Restored,
            background_color: crate::bitmap::Color::default(),
            visible: false,
            erase_background: true,
            always_on_top: false,
            transparent: false,
            drag_and_drop_enabled: false,
            client_size_limits: ClientSizeLimits::default(),
            popup_placement: None,
            snapping_mode: WindowSnappingMode::Disabled,
            snapping_role: WindowSnappingRole::Independent,
        }
    }
}

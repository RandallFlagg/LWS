//! Window styles, backend IDs, snapping, placement, and related enums.
//!
//! Replaces `LLUtils::BitFlags` and `LLUtils::EnumClassBitwise` usage in `LWS::WindowTypes`.

/// Backend identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum BackendId {
    #[default]
    Undefined,
    Win32,
    WinUI,
    Wayland,
    X11,
}

/// Window style flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum WindowStyle {
    NoStyle = 0,
    Caption = 1 << 0,
    CloseButton = 1 << 1,
    ResizableBorder = 1 << 2,
    MinimizeButton = 1 << 3,
    MaximizeButton = 1 << 4,
}

/// Bitflags container for [`WindowStyle`].
///
/// Mirrors `LLUtils::BitFlags<WindowStyle>` from the C++ codebase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct WindowStyleFlags {
    bits: u32,
}

impl WindowStyleFlags {
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    pub const fn all() -> Self {
        Self {
            bits: WindowStyle::Caption as u32
                | WindowStyle::CloseButton as u32
                | WindowStyle::ResizableBorder as u32
                | WindowStyle::MinimizeButton as u32
                | WindowStyle::MaximizeButton as u32,
        }
    }

    pub const fn from_bits_truncate(bits: u32) -> Self {
        Self { bits }
    }

    pub const fn contains(self, style: WindowStyle) -> bool {
        self.bits & (style as u32) != 0
    }

    pub const fn insert(&mut self, style: WindowStyle) {
        self.bits |= style as u32;
    }

    pub const fn remove(&mut self, style: WindowStyle) {
        self.bits &= !(style as u32);
    }

    pub const fn bits(self) -> u32 {
        self.bits
    }

    pub const fn is_empty(self) -> bool {
        self.bits == 0
    }
}

/// Operator-style convenience: `|` combines two styles into flags.
impl std::ops::BitOr<WindowStyle> for WindowStyleFlags {
    type Output = Self;
    fn bitor(self, rhs: WindowStyle) -> Self::Output {
        Self {
            bits: self.bits | (rhs as u32),
        }
    }
}

/// `|` combines two WindowStyle values into flags.
impl std::ops::BitOr for WindowStyle {
    type Output = WindowStyleFlags;
    fn bitor(self, rhs: Self) -> Self::Output {
        WindowStyleFlags {
            bits: (self as u32) | (rhs as u32),
        }
    }
}

/// Magnetic edge alignment during interactive movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum WindowSnappingMode {
    #[default]
    Disabled,
    ScreenEdges,
    OtherWindows,
    ScreenEdgesAndOtherWindows,
}

/// Attachment role for window snapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum WindowSnappingRole {
    #[default]
    Independent,
    Leader,
    Follower,
}

/// Snapping state returned by `Window::GetSnappingState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct WindowSnappingState {
    pub role: WindowSnappingRole,
    pub attached_to_leader: bool,
    pub follower_count: usize,
}

/// Direction a popup extends from its anchor point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PopupGravity {
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Default for PopupGravity {
    fn default() -> Self {
        PopupGravity::DownRight
    }
}

/// Parent-relative placement for popup windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PopupPlacement {
    pub anchor: super::window_types::Point,
    pub gravity: PopupGravity,
    pub offset: super::window_types::Point,
    pub size: super::window_types::LogicalSize,
    pub adjust_to_screen: bool,
}

impl Default for PopupPlacement {
    fn default() -> Self {
        Self {
            anchor: super::window_types::Point::default(),
            gravity: PopupGravity::DownRight,
            offset: super::window_types::Point::default(),
            size: super::window_types::LogicalSize::default(),
            adjust_to_screen: true,
        }
    }
}

/// Position and logical client size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct WindowPlacement {
    pub position: Option<super::window_types::Point>,
    pub client_size: super::window_types::LogicalSize,
}

/// Omitted fields remain unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct WindowPlacementRequest {
    pub position: Option<super::window_types::Point>,
    pub client_size: Option<super::window_types::LogicalSize>,
}

/// Application-specified client-area resize limits in logical units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ClientSizeLimits {
    pub minimum: super::window_types::LogicalSize,
    pub maximum: super::window_types::LogicalSize,
}

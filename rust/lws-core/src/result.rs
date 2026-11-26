//! `Result` enum matching the C++ `LWS::Result` values.

/// Result codes returned by LWS APIs.
///
/// Mirrors the C++ `LWS::Result` enum exactly, including discriminant values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Result {
    Success = 0,
    Failure,
    InvalidArgument,
    InvalidState,
    NotSupported,
    AlreadyCreated,
    NotCreated,
    PlatformNotInitialized,
    IncompatibleThreadApartment,
}

impl Result {
    /// Returns `true` if the result indicates success.
    #[must_use]
    pub fn is_success(self) -> bool {
        self == Result::Success
    }
}

impl Default for Result {
    fn default() -> Self {
        Result::Success
    }
}

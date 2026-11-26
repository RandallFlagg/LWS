//! Platform-native string types.
//!
//! Replaces `LLUtils::StringDefs.h` (`native_string_type`, `native_char_type`).

/// Platform-native character type: `u16` on Windows, `u8` on Linux.
#[cfg(target_os = "windows")]
pub type CharType = u16;

#[cfg(not(target_os = "windows"))]
pub type CharType = u8;

/// Platform-native string type: `String` built from `CharType`.
///
/// On Windows this represents UTF-16; on Linux it is UTF-8.
pub type StringType = String;

/// Borrowed platform-native string view.
pub type StringViewType<'a> = std::borrow::Cow<'a, str>;

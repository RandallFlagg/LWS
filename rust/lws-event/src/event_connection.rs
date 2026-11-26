//! Event connection handle — thread-affine, movable, disconnectable.

/// Opaque connection handle returned by `listen`.
pub struct EventConnection {}

impl EventConnection {
    pub fn disconnect(&mut self) {}
    pub fn is_connected(&self) -> bool {
        false
    }
}

//! Listener state with pending-list mutation during dispatch.

/// A listener registration.
pub struct Listener {}

/// Listener state managing registrations and dispatch.
pub struct ListenerState {}

impl ListenerState {
    pub fn new() -> Self {
        Self {}
    }
}

/// Event type alias — concrete enum defined in lws-core or lws-platform.
pub type AnyEvent = ();

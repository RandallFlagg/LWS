//! Listener/event system for LWS.
//!
//! Provides registration, dispatch, pending-list mutation during dispatch,
//! and Close semantics — reimplemented idiomatically in Rust without
//! `shared_ptr`/`weak_ptr`.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod event_connection;
pub mod listener_state;

pub use listener_state::{EventConnection, ListenerState};

//! qrush-bridge — the transport lego: the bounded event channel, the
//! engine drainer, and the ViewModel (`UiState`) the dumb views read.
//!
//! One bridge per engine (never a global `Once`).

pub mod bridge;
pub mod demo;
pub mod panel;
pub mod state;
pub mod workspace;

pub use panel::Panel;
pub use state::{Activity, Shared, UiState};

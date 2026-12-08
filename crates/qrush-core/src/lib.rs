//! QRUSH IDE domain layer.
//!
//! Pure Rust: no NSH, no Android, no IO. Everything enters through ports
//! (traits) and leaves through [`events::DomainEvent`]. Infrastructure
//! implements the ports; the UI reads projections and emits commands.

pub mod error;
pub mod events;
pub mod path_mapper;
pub mod ports;

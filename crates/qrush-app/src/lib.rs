//! QRUSH IDE — composition root.
//!
//! Layers (inward dependencies): `qrush-app` wires the UI (this crate's
//! `features` + `ui`) to `qrush-core` ports and `qrush-infra` adapters.
//! The engine thread stays light: background work crosses the bridge as
//! `DomainEvent`s.

mod bridge;
mod demo;
mod features;
mod shell;
mod state;
mod ui;

use nsh_core::prelude::*;

/// JetBrains Mono, embedded (OFL license). Registered through `assets!()`.
#[allow(dead_code)]
const JETBRAINS: FontAsset = asset!("fonts/JetBrainsMono-Regular.ttf");

#[native_module("qrush/native")]
fn native(registry: &mut Registry) {
    registry.assets(assets!());
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let state = state::UiState::new();
    bridge::start(&state);
    shell::ide_shell(state)
}

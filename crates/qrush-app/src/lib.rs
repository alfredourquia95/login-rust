//! QRUSH IDE — composition root.
//!
//! Wires the legos: the bridge (ViewModel + transport) and the feature
//! panels (dumb views) into the shell layout. Business logic lives in
//! `qrush-core` and its infra adapters, never here.

mod registry;
mod shell;
mod spike;
mod pty_setup;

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
    let mut state = qrush_bridge::state::UiState::new();
    state.run_spike = spike::runner();
    qrush_bridge::bridge::start(&state);
    pty_setup::wire(&mut state);
    shell::ide_shell(state, registry::panels())
}

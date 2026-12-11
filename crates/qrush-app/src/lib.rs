//! QRUSH IDE — composition root.
//!
//! Wires the legos: the bridge (ViewModel + transport) and the feature
//! panels (dumb views) into the shell layout. Business logic lives in
//! `qrush-core` and its infra adapters, never here.

mod chrome;
mod pty_setup;
mod registry;
mod shell;
mod spike;
mod workspace;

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
    {
        // The terminal bumps `shell_restart` when the user asks for a new shell.
        let restart = state.shell_restart;
        let pty = state.pty.clone();
        effect(move || {
            if restart.get() == 0 {
                return;
            }
            if let Some(pty) = &pty {
                pty_setup::spawn_shell(pty.clone());
            }
        });
    }
    shell::ide_shell(state, registry::panels())
}

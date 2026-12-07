//! login-rust — an IDE shell built with NSH, targeting Android first.
//!
//! Layers (clean architecture):
//! - `domain`: pure state and data (`Workspace`, files, documents).
//! - `ui`: the app's styled layer over `nsh/base` (tokens, panel, button).
//! - `features`: one module per panel, composing `ui` + `nsh/base`.
//! - `App`: the root, wires the features into the dock shell.

mod domain;
mod features;
mod ui;

use nsh_core::prelude::*;

#[native_module("login-rust/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    features::shell::ide_shell()
}

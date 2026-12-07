//! Feature modules: one per IDE panel. Each composes `crate::ui` and
//! `nsh/base`, and reads `crate::domain`.

pub mod editor_area;
pub mod explorer;
pub mod shell;
pub mod status_bar;
pub mod terminal_panel;

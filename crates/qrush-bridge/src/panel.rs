//! The `Panel` contract: the only thing the shell knows about a feature.
//!
//! Every feature crate implements this trait for its panel(s). The shell
//! composes a `Vec<Box<dyn Panel>>` by `id`, never importing a concrete
//! feature — so adding, removing, replacing or reordering a panel does not
//! touch the shell's logic.

use nsh_core::prelude::*;

use crate::state::Shared;

/// A dumb-view panel: renders the ViewModel and emits commands through it.
/// Implementations must not do IO, spawn processes or call infra directly.
pub trait Panel {
    /// Stable id the shell uses to place the panel (e.g. "sidebar").
    fn id(&self) -> &'static str;
    /// Human title (for tabs, headers, debugging).
    fn title(&self) -> &'static str;
    /// Draw the panel from the ViewModel. Pure presentation.
    fn render(&self, state: &Shared) -> AnyElement;
}

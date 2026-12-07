//! Workspace state: which file is selected, which documents are open,
//! and the dock layout the user arranges. Pure state, no rendering.

use std::collections::BTreeMap;

use nsh_base::dock::DockAreaLayout;
use nsh_core::prelude::*;

use super::files::{Document, FileNode, demo_documents, demo_project};

/// The ids of the panels the IDE's dock knows.
pub const PANEL_EXPLORER: &str = "explorer";
pub const PANEL_EDITOR: &str = "editor";
pub const PANEL_OUTLINE: &str = "outline";
pub const PANEL_PROBLEMS: &str = "problems";
pub const PANEL_TERMINAL: &str = "terminal";

/// The IDE's whole mutable state, one struct so features read and write
/// the same values.
pub struct Workspace {
    /// The project tree.
    pub files: Vec<FileNode>,
    /// Open documents by file id.
    pub documents: BTreeMap<String, Document>,
    /// The file selected in the explorer (opens it in the editor).
    pub selected_file: Signal<Option<SharedString>>,
    /// The dock layout the user rearranges; persisted across runs later.
    pub layout: Signal<DockAreaLayout>,
}

impl Workspace {
    pub fn new() -> Self {
        Self {
            files: demo_project(),
            documents: demo_documents(),
            selected_file: signal(None),
            layout: signal(default_layout()),
        }
    }

    /// The file id currently open in the editor area.
    #[allow(dead_code)]
    pub fn active_file(&self) -> Option<SharedString> {
        self.selected_file.get()
    }

    /// Select a file: opening it in the editor if it is a document.
    #[allow(dead_code)]
    pub fn open_file(&self, id: &str) {
        if self.documents.contains_key(id) {
            self.selected_file.set(Some(SharedString::from(id.to_string())));
        }
    }
}

/// The IDE's default dock arrangement: explorer on the left, terminal at
/// the bottom, problems on the right, editor in the center.
pub fn default_layout() -> DockAreaLayout {
    use nsh_base::dock::{DockLayout, DockPlacement, DockRegion};

    DockAreaLayout::new(DockLayout::tabs().panel(PANEL_EDITOR))
        .with_dock(
            DockPlacement::Left,
            DockRegion::new(DockLayout::tabs().panel(PANEL_EXPLORER)),
        )
        .with_dock(
            DockPlacement::Right,
            DockRegion::new(DockLayout::tabs().panel(PANEL_PROBLEMS).panel(PANEL_OUTLINE)),
        )
        .with_dock(
            DockPlacement::Bottom,
            DockRegion::new(DockLayout::tabs().panel(PANEL_TERMINAL)),
        )
}

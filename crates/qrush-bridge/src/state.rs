//! UI state: signals the features read and write, plus the session store
//! (the app's one Phase-0 adapter). The domain itself lives in
//! `qrush-core`; this is presentation state only.

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::prelude::*;
use qrush_core::events::SessionId;
use qrush_core::ports::{PtyPort, StorePort, session_keys};
use qrush_infra_pty::PortablePtyAdapter;
use qrush_infra_store::SessionStore;
use std::sync::Arc;

use crate::demo::{self, Document, FileNode};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Explorer,
    Search,
    Git,
    Debug,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorPane {
    Primary,
    Secondary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalLayout {
    Side,
    Half,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshPreset {
    Mono,
    Bruma,
    Puro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchMode {
    Auto,
    Touch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceCommand {
    OpenPanel(SharedString),
    ClosePanel(SharedString),
    ApplyPreset(u8),
    SetTerminalLayout(TerminalLayout),
    ToggleSplitEditor,
    SwapEditors,
    CloseSecondaryEditor,
}

pub struct UiState {
    pub files: Vec<FileNode>,
    pub documents: BTreeMap<&'static str, Document>,
    /// Files with an open editor tab, in tab order.
    pub open_files: Signal<Vec<SharedString>>,
    /// The focused tab in the primary editor.
    pub active_file: Signal<Option<SharedString>>,
    pub secondary_file: Signal<Option<SharedString>>,
    pub focused_editor: Signal<EditorPane>,
    pub split_editor: Signal<bool>,
    pub focused_panel: Signal<Option<SharedString>>,
    pub workspace_commands: Signal<Vec<WorkspaceCommand>>,
    pub terminal_layout: Signal<TerminalLayout>,
    pub glass_blur: Signal<f32>,
    pub glass_alpha: Signal<f32>,
    pub mesh_preset: Signal<MeshPreset>,
    pub touch_mode: Signal<TouchMode>,
    /// Which activity-bar section the sidebar shows.
    pub activity: Signal<Activity>,
    pub terminal_visible: Signal<bool>,
    pub palette_open: Signal<bool>,
    /// Spike F0: events drained from the background producer.
    pub bridge_ticks: Signal<u64>,
    /// uProot spike: log lines projected from `DomainEvent::BuildProgress`.
    pub spike_log: Signal<Vec<SharedString>>,
    /// The container-spike command, wired by the composition root (app).
    /// The view only invokes it; it never touches infra itself.
    pub run_spike: std::rc::Rc<dyn Fn(&Shared)>,
    /// The terminal's ref: the bridge writes PTY output through its API.
    pub terminal_ref: ComponentRef<nsh_base::Terminal>,
    /// Last size in cells reported by `on_resize`; the PTY is (re)sized
    /// from it when a session starts, since `on_resize` fires only once
    /// the terminal is laid out.
    pub terminal_size: Signal<Option<(u16, u16)>>,
    /// The PTY session backing the terminal, once spawned.
    pub pty_session: Signal<Option<SessionId>>,
    /// True once the shell process ended (EOF/error or failed spawn); the
    /// terminal view shows a "restart shell" affordance while set.
    pub shell_dead: Signal<bool>,
    /// Bump to request a fresh shell; observed by the app root.
    pub shell_restart: Signal<u64>,
    /// The PTY adapter, wired by the composition root (app). `Arc` because
    /// the adapter is `Send`: the background thread spawns the shell with it.
    pub pty: Option<Arc<PortablePtyAdapter>>,
    pub store: SessionStore,
}

pub type Shared = Rc<UiState>;

impl UiState {
    pub fn new() -> Self {
        let store = SessionStore::in_memory().expect("in-memory session store");
        let state = Self {
            files: demo::project_tree(),
            documents: demo::documents(),
            open_files: signal(Vec::new()),
            active_file: signal(None),
            secondary_file: signal(None),
            focused_editor: signal(EditorPane::Primary),
            split_editor: signal(false),
            focused_panel: signal(Some(SharedString::from("editor:primary"))),
            workspace_commands: signal(Vec::new()),
            terminal_layout: signal(TerminalLayout::Side),
            glass_blur: signal(22.0),
            glass_alpha: signal(0.42),
            mesh_preset: signal(MeshPreset::Bruma),
            touch_mode: signal(TouchMode::Auto),
            activity: signal(Activity::Explorer),
            terminal_visible: signal(true),
            palette_open: signal(false),
            bridge_ticks: signal(0),
            spike_log: signal(Vec::new()),
            run_spike: std::rc::Rc::new(|_state: &Shared| {}),
            terminal_ref: component_ref::<nsh_base::Terminal>(),
            terminal_size: signal(None),
            pty_session: signal(None),
            shell_dead: signal(false),
            shell_restart: signal(0),
            pty: None,
            store,
        };
        state.restore_session();
        state
    }

    /// Session restore: reopen the file that was open last run.
    fn restore_session(&self) {
        if let Ok(Some(last)) = self.store.get(session_keys::LAST_OPEN_FILE) {
            if self.documents.contains_key(last.as_str()) {
                let id = SharedString::from(last);
                self.open_files.set(vec![id.clone()]);
                self.active_file.set(Some(id));
            }
        }
    }

    /// Open a file in the focused editor (idempotent) and persist the
    /// primary editor's last open file.
    pub fn open_file(self: &Rc<Self>, id: SharedString) {
        self.open_file_in(self.focused_editor.get(), id);
    }

    pub fn open_file_in(self: &Rc<Self>, pane: EditorPane, id: SharedString) {
        if !self.documents.contains_key(id.as_str()) {
            return;
        }
        let mut tabs = self.open_files.get();
        if !tabs.contains(&id) {
            tabs.push(id.clone());
            self.open_files.set(tabs);
        }
        match pane {
            EditorPane::Primary => {
                self.active_file.set(Some(id.clone()));
                let _ = self.store.set(session_keys::LAST_OPEN_FILE, &id);
                self.workspace_command(WorkspaceCommand::OpenPanel(SharedString::from(
                    "editor:primary",
                )));
            }
            EditorPane::Secondary => {
                self.secondary_file.set(Some(id.clone()));
                self.split_editor.set(true);
                self.workspace_command(WorkspaceCommand::OpenPanel(SharedString::from(
                    "editor:secondary",
                )));
            }
        }
        self.focused_editor.set(pane);
    }

    /// Close a tab; focus the nearest remaining one in each editor that
    /// showed it.
    pub fn close_file(self: &Rc<Self>, id: &SharedString) {
        let mut tabs = self.open_files.get();
        let Some(index) = tabs.iter().position(|t| t == id) else {
            return;
        };
        tabs.remove(index);
        self.open_files.set(tabs.clone());
        let next = tabs
            .get(index)
            .or_else(|| tabs.get(index.wrapping_sub(1)))
            .cloned();
        if self.active_file.get().as_ref() == Some(id) {
            self.active_file.set(next.clone());
        }
        if self.secondary_file.get().as_ref() == Some(id) {
            self.secondary_file.set(next);
        }
    }

    pub fn select_file(&self, id: SharedString) {
        self.select_file_in(EditorPane::Primary, id);
    }

    pub fn select_file_in(&self, pane: EditorPane, id: SharedString) {
        if !self.open_files.get().contains(&id) {
            return;
        }
        match pane {
            EditorPane::Primary => self.active_file.set(Some(id)),
            EditorPane::Secondary => self.secondary_file.set(Some(id)),
        }
        self.focused_editor.set(pane);
    }

    pub fn focus_panel(&self, id: SharedString) {
        if id.as_str() == "editor:primary" {
            self.focused_editor.set(EditorPane::Primary);
        } else if id.as_str() == "editor:secondary" {
            self.focused_editor.set(EditorPane::Secondary);
        }
        self.focused_panel.set(Some(id));
    }

    pub fn workspace_command(&self, command: WorkspaceCommand) {
        self.workspace_commands
            .update(|commands| commands.push(command));
    }

    pub fn open_panel(&self, id: SharedString) {
        self.focus_panel(id.clone());
        self.workspace_command(WorkspaceCommand::OpenPanel(id));
    }

    pub fn swap_editors(&self) {
        let primary = self.active_file.get();
        let secondary = self.secondary_file.get();
        self.active_file.set(secondary);
        self.secondary_file.set(primary);
    }

    pub fn run_project(&self) {
        self.open_panel(SharedString::from("terminal:main"));
        if let (Some(pty), Some(session)) = (self.pty.clone(), self.pty_session.get()) {
            spawn(async move {
                let _ = pty.write(session, b"cargo run --release\n").await;
            });
        }
    }

    pub fn shared(self) -> Shared {
        Rc::new(self)
    }

    /// Append a line to the spike log (capped at 200 lines).
    pub fn log_spike(&self, line: impl Into<SharedString>) {
        let mut lines = self.spike_log.get();
        lines.push(line.into());
        if lines.len() > 200 {
            let drop = lines.len() - 200;
            lines.drain(0..drop);
        }
        self.spike_log.set(lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn EditorStateContract() -> impl IntoElement {
        let state = UiState::new().shared();
        state.open_file(SharedString::from("Cargo.toml"));
        state.open_file_in(EditorPane::Secondary, SharedString::from("README.md"));
        assert_eq!(
            state.active_file.get(),
            Some(SharedString::from("Cargo.toml"))
        );
        assert_eq!(
            state.secondary_file.get(),
            Some(SharedString::from("README.md"))
        );
        assert_eq!(state.focused_editor.get(), EditorPane::Secondary);
        assert!(state.split_editor.get());
        assert_eq!(state.open_files.get().len(), 2);

        state.swap_editors();
        assert_eq!(
            state.active_file.get(),
            Some(SharedString::from("README.md"))
        );
        assert_eq!(
            state.secondary_file.get(),
            Some(SharedString::from("Cargo.toml"))
        );
        assert_eq!(state.open_files.get().len(), 2);

        let state = UiState::new().shared();
        state.open_file(SharedString::from("Cargo.toml"));
        state.open_file_in(EditorPane::Secondary, SharedString::from("README.md"));
        state.close_file(&SharedString::from("Cargo.toml"));
        assert_eq!(
            state.active_file.get(),
            Some(SharedString::from("README.md"))
        );
        assert!(
            !state
                .open_files
                .get()
                .contains(&SharedString::from("Cargo.toml"))
        );

        text("Editor state tests passed")
    }

    #[test]
    fn editor_state_contract_runs_inside_the_engine() {
        let config = EngineConfig::new(nsh_testing::windowed_root::<EditorStateContract>());
        let mut app = Headless::start(config).expect("the engine starts");
        app.wait_for("Editor state tests passed").unwrap();
    }
}

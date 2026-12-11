//! UI state: signals the features read and write, plus the session store
//! (the app's one Phase-0 adapter). The domain itself lives in
//! `qrush-core`; this is presentation state only.

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::prelude::*;
use qrush_core::events::SessionId;
use qrush_core::ports::{StorePort, session_keys};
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

pub struct UiState {
    pub files: Vec<FileNode>,
    pub documents: BTreeMap<&'static str, Document>,
    /// Files with an open editor tab, in tab order.
    pub open_files: Signal<Vec<SharedString>>,
    /// The focused editor tab.
    pub active_file: Signal<Option<SharedString>>,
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

    /// Open a file in a tab (idempotent) and focus it. Persisted as the
    /// session's last open file.
    pub fn open_file(self: &Rc<Self>, id: SharedString) {
        if !self.documents.contains_key(id.as_str()) {
            return;
        }
        let mut tabs = self.open_files.get();
        if !tabs.contains(&id) {
            tabs.push(id.clone());
            self.open_files.set(tabs);
        }
        self.active_file.set(Some(id.clone()));
        let _ = self.store.set(session_keys::LAST_OPEN_FILE, &id);
    }

    /// Close a tab; focus the nearest remaining one.
    pub fn close_file(self: &Rc<Self>, id: &SharedString) {
        let mut tabs = self.open_files.get();
        let Some(index) = tabs.iter().position(|t| t == id) else { return };
        tabs.remove(index);
        self.open_files.set(tabs.clone());
        if self.active_file.get().as_ref() == Some(id) {
            let next = tabs
                .get(index)
                .or_else(|| tabs.get(index.wrapping_sub(1)))
                .cloned();
            self.active_file.set(next);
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

//! The domain's event vocabulary. Commands go in through the ports;
//! `DomainEvent`s come out and are projected onto UI signals by the bridge.

use std::path::PathBuf;

pub type SessionId = u64;
pub type RepoId = String;
pub type RequestId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Modified,
    Untracked,
    Ignored,
    Staged,
    Conflict,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatusEntry {
    pub path: PathBuf,
    pub status: FileStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
    Hint,
}

/// The domain's own diagnostic: core does not depend on `lsp-types`.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub line: u32,
    pub column: u32,
    pub severity: DiagnosticSeverity,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompletionItem {
    pub label: String,
    pub kind: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DomainEvent {
    ContainerReady { distro: String },
    /// A PTY session was spawned on a background thread; the bridge
    /// records it on the engine so the view can write to it.
    PtySessionStarted { session: SessionId },
    PtyOutput { session: SessionId, bytes: Vec<u8> },
    /// The shell process behind a PTY session ended (EOF or read error);
    /// the session id is no longer usable.
    PtyExited { session: SessionId },
    FsChanged { paths: Vec<PathBuf> },
    GitStatusUpdated { repo: RepoId, entries: Vec<StatusEntry> },
    LspDiagnostics { uri: String, diagnostics: Vec<Diagnostic> },
    LspCompletion { request: RequestId, items: Vec<CompletionItem> },
    BuildProgress { line: String },
    ToastRequested { msg: String, kind: ToastKind },
}

//! The ports: what the domain needs from the outside world.
//!
//! `qrush-infra` implements these traits; tests implement them with mocks.
//! Async ports use `async_trait` so they stay object-safe.

use async_trait::async_trait;
use std::path::{Path, PathBuf};

use crate::error::CoreResult;
use crate::events::{CompletionItem, Diagnostic, SessionId, StatusEntry};

/// What a container execution returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutput {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Phase 1. uProot adapter (proot fallback) in `qrush-infra`.
#[async_trait]
pub trait ContainerPort: Send + Sync {
    async fn is_ready(&self) -> bool;
    async fn bootstrap(&self, rootfs: &Path) -> CoreResult<()>;
    async fn exec(&self, command: &str) -> CoreResult<ExecOutput>;
}

/// Phase 1. portable-pty adapter.
#[async_trait]
pub trait PtyPort: Send + Sync {
    /// Spawn a shell in the container; output arrives as
    /// `DomainEvent::PtyOutput` on the event channel.
    async fn spawn_shell(&self, command: &str) -> CoreResult<SessionId>;
    async fn write(&self, session: SessionId, data: &[u8]) -> CoreResult<()>;
    async fn resize(&self, session: SessionId, cols: u16, rows: u16) -> CoreResult<()>;
    async fn close(&self, session: SessionId) -> CoreResult<()>;
}

/// Phase 2. std::fs adapter (host side of the rootfs).
#[async_trait]
pub trait FsPort: Send + Sync {
    async fn read_dir(&self, path: &Path) -> CoreResult<Vec<PathBuf>>;
    async fn read_file(&self, path: &Path) -> CoreResult<String>;
    async fn write_file(&self, path: &Path, contents: &str) -> CoreResult<()>;
}

/// Phase 2. notify + debouncer adapter. Changes arrive as
/// `DomainEvent::FsChanged`.
#[async_trait]
pub trait WatcherPort: Send + Sync {
    async fn watch(&self, path: &Path) -> CoreResult<()>;
    async fn unwatch(&self, path: &Path) -> CoreResult<()>;
}

/// Phase 2. gix-status (read) + git CLI in the container (write).
#[async_trait]
pub trait VcsPort: Send + Sync {
    async fn status(&self, repo: &Path) -> CoreResult<Vec<StatusEntry>>;
    async fn current_branch(&self, repo: &Path) -> CoreResult<String>;
    /// add/commit/push run through the container's git binary.
    async fn commit(&self, repo: &Path, message: &str) -> CoreResult<()>;
    async fn push(&self, repo: &Path) -> CoreResult<ExecOutput>;
}

/// Phase 3. async-lsp client against rust-analyzer in the container.
#[async_trait]
pub trait LspPort: Send + Sync {
    async fn start(&self, root: &Path) -> CoreResult<()>;
    async fn open_document(&self, uri: &str, text: &str) -> CoreResult<()>;
    async fn change_document(&self, uri: &str, text: &str) -> CoreResult<()>;
    async fn completion(&self, uri: &str, line: u32, column: u32)
        -> CoreResult<Vec<CompletionItem>>;
    async fn diagnostics(&self, uri: &str) -> CoreResult<Vec<Diagnostic>>;
}

/// Phase 0. rusqlite adapter in `qrush-infra`. Synchronous on purpose:
/// session writes are tiny; callers stay off the engine thread.
pub trait StorePort: Send + Sync {
    fn get(&self, key: &str) -> CoreResult<Option<String>>;
    fn set(&self, key: &str, value: &str) -> CoreResult<()>;
    fn delete(&self, key: &str) -> CoreResult<()>;
}

/// Well-known session keys.
pub mod session_keys {
    pub const LAST_OPEN_FILE: &str = "session.last_open_file";
    pub const SIDEBAR_WIDTH: &str = "session.sidebar_width";
    pub const TERMINAL_HEIGHT: &str = "session.terminal_height";
    pub const TERMINAL_VISIBLE: &str = "session.terminal_visible";
}

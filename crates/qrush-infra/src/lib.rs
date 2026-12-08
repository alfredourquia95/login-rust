//! QRUSH IDE infrastructure: the adapters that implement `qrush-core`
//! ports. Phase 0 ships the session store; container/pty/fs/git/lsp
//! adapters land in their own phases behind the same traits.

pub mod store;

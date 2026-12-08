//! The domain's error type: one enum every port returns.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// The container is not bootstrapped or not running.
    ContainerNotReady,
    /// An external process exited unsuccessfully.
    ProcessFailed { code: Option<i32>, stderr: String },
    /// A path could not be translated host <-> guest.
    PathNotMapped(String),
    /// An IO failure, reduced to its message so core stays IO-free.
    Io(String),
    /// A storage failure.
    Store(String),
    /// The operation is not supported by this adapter.
    Unsupported(&'static str),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContainerNotReady => write!(f, "container not ready"),
            Self::ProcessFailed { code, stderr } => {
                write!(f, "process failed (code {:?}): {}", code, stderr)
            }
            Self::PathNotMapped(p) => write!(f, "path not mapped: {}", p),
            Self::Io(msg) => write!(f, "io error: {}", msg),
            Self::Store(msg) => write!(f, "store error: {}", msg),
            Self::Unsupported(what) => write!(f, "unsupported: {}", what),
        }
    }
}

impl std::error::Error for CoreError {}

pub type CoreResult<T> = Result<T, CoreError>;

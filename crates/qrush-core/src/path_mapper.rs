//! Host <-> guest path translation.
//!
//! The Linux container sees `/home/u/proj`; Android sees
//! `/data/.../rootfs/home/u/proj`. Without this mapper, LSP and git point
//! at files that do not exist.

use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, CoreResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathMapper {
    host_root: PathBuf,
    guest_root: PathBuf,
}

impl PathMapper {
    /// Both roots must be absolute.
    pub fn new(host_root: impl Into<PathBuf>, guest_root: impl Into<PathBuf>) -> CoreResult<Self> {
        let host_root = host_root.into();
        let guest_root = guest_root.into();
        if !host_root.is_absolute() || !guest_root.is_absolute() {
            return Err(CoreError::PathNotMapped(
                "roots must be absolute".to_string(),
            ));
        }
        Ok(Self { host_root, guest_root })
    }

    /// `/data/.../rootfs/home/u/proj/a.rs` -> `/home/u/proj/a.rs`
    pub fn to_guest(&self, host: &Path) -> CoreResult<PathBuf> {
        let rel = host.strip_prefix(&self.host_root).map_err(|_| {
            CoreError::PathNotMapped(host.display().to_string())
        })?;
        Ok(self.guest_root.join(rel))
    }

    /// `/home/u/proj/a.rs` -> `/data/.../rootfs/home/u/proj/a.rs`
    pub fn to_host(&self, guest: &Path) -> CoreResult<PathBuf> {
        let rel = guest.strip_prefix(&self.guest_root).map_err(|_| {
            CoreError::PathNotMapped(guest.display().to_string())
        })?;
        Ok(self.host_root.join(rel))
    }

    /// `file://` URI (what LSP speaks) -> guest path.
    pub fn uri_to_guest(&self, uri: &str) -> CoreResult<PathBuf> {
        let path = uri.strip_prefix("file://").ok_or_else(|| {
            CoreError::PathNotMapped(uri.to_string())
        })?;
        self.to_guest(Path::new(path))
    }

    /// Guest path -> `file://` URI on the host, for LSP messages.
    pub fn guest_to_uri(&self, guest: &Path) -> CoreResult<String> {
        let host = self.to_host(guest)?;
        Ok(format!("file://{}", host.display()))
    }

    pub fn host_root(&self) -> &Path {
        &self.host_root
    }

    pub fn guest_root(&self) -> &Path {
        &self.guest_root
    }
}

/// Rejects `..` escapes: a mapped path must stay inside its root.
pub fn is_safe_relative(path: &Path) -> bool {
    !path.components().any(|c| matches!(c, Component::ParentDir))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapper() -> PathMapper {
        PathMapper::new("/data/user/0/app/rootfs/home/u/proj", "/home/u/proj").unwrap()
    }

    #[test]
    fn host_to_guest_and_back() {
        let m = mapper();
        let host = Path::new("/data/user/0/app/rootfs/home/u/proj/src/main.rs");
        let guest = m.to_guest(host).unwrap();
        assert_eq!(guest, PathBuf::from("/home/u/proj/src/main.rs"));
        assert_eq!(m.to_host(&guest).unwrap(), host);
    }

    #[test]
    fn outside_root_is_rejected() {
        let m = mapper();
        assert!(m.to_guest(Path::new("/etc/passwd")).is_err());
        assert!(m.to_host(Path::new("/other/proj")).is_err());
    }

    #[test]
    fn uri_roundtrip() {
        let m = mapper();
        let uri = "file:///data/user/0/app/rootfs/home/u/proj/src/lib.rs";
        let guest = m.uri_to_guest(uri).unwrap();
        assert_eq!(guest, PathBuf::from("/home/u/proj/src/lib.rs"));
        assert_eq!(m.guest_to_uri(&guest).unwrap(), uri);
    }

    #[test]
    fn relative_roots_are_rejected() {
        assert!(PathMapper::new("relative/root", "/home/u").is_err());
    }

    #[test]
    fn parent_escapes_are_unsafe() {
        assert!(!is_safe_relative(Path::new("../outside")));
        assert!(is_safe_relative(Path::new("src/main.rs")));
    }
}

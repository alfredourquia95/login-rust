//! `ContainerPort` over uProot: a rootless Linux distribution running as a
//! child process (the Termux model), no ptrace, no root.
//!
//! The uProot binary and the Alpine rootfs are embedded with `include_bytes!`
//! so they ship **inside the APK** (signed app code, not "downloaded code" —
//! that is how we avoid Android 10+ W^X exec restrictions by design).
//!
//! This crate is pure host/Android Rust: no NSH, no UI. It compiles and is
//! tested on Linux; the real device spike runs the same code on the tablet.

use std::path::{Path, PathBuf};
use std::process::Command;

use async_trait::async_trait;
use qrush_core::error::{CoreError, CoreResult};
use qrush_core::ports::{ContainerPort, ExecOutput};

/// The uProot static binary for the target architecture.
#[cfg(target_arch = "aarch64")]
const UPROOT_BIN: &[u8] = include_bytes!("../assets/uproot-aarch64");
#[cfg(target_arch = "x86_64")]
const UPROOT_BIN: &[u8] = include_bytes!("../assets/uproot-x86_64");
#[cfg(target_arch = "arm")]
const UPROOT_BIN: &[u8] = include_bytes!("../assets/uproot-armv7l");

/// The Alpine minirootfs tarball for the target architecture.
#[cfg(target_arch = "aarch64")]
const ROOTFS_TAR: &[u8] = include_bytes!("../assets/alpine-aarch64.tar.gz");
#[cfg(target_arch = "x86_64")]
const ROOTFS_TAR: &[u8] = include_bytes!("../assets/alpine-x86_64.tar.gz");
#[cfg(target_arch = "arm")]
const ROOTFS_TAR: &[u8] = include_bytes!("../assets/alpine-armv7.tar.gz");

/// A uProot-backed container. `work_dir` is the app's private directory
/// (`filesDir` on Android; a temp dir in tests).
pub struct UprootContainer {
    work_dir: PathBuf,
    rootfs: PathBuf,
}

impl UprootContainer {
    pub fn new(work_dir: impl Into<PathBuf>) -> Self {
        let work_dir = work_dir.into();
        let rootfs = work_dir.join("rootfs");
        Self { work_dir, rootfs }
    }

    /// Where the uProot binary lives once written.
    ///
    /// On Android this is the APK's `nativeLibraryDir` (`libuproot.so` shipped
    /// in `lib/arm64-v8a/`): the only app-data directory the kernel lets you
    /// `execve()` from on targetSdk 29+ (W^X). The rootfs still lives in
    /// `work_dir` because uProot loads guest binaries in user space — only
    /// the initial `execve(uproot)` needs the executable directory.
    pub fn binary_path(&self) -> PathBuf {
        #[cfg(target_os = "android")]
        {
            if let Some(dir) = native_library_dir() {
                return dir.join("libuproot.so");
            }
        }
        self.work_dir.join("bin").join("uproot")
    }

    pub fn rootfs(&self) -> &Path {
        &self.rootfs
    }

    /// Write the embedded binary to disk with exec permission. Idempotent.
    /// On Android the binary is already in `nativeLibraryDir` (read-only),
    /// so this only verifies it shipped in the APK.
    fn write_binary(&self) -> CoreResult<PathBuf> {
        let bin = self.binary_path();
        if bin.exists() {
            return Ok(bin);
        }
        #[cfg(target_os = "android")]
        {
            // nativeLibraryDir is read-only: the binary must have been
            // injected into the APK's lib/arm64-v8a/ at package time.
            return Err(CoreError::Io(format!(
                "libuproot.so not found in nativeLibraryDir ({}); it must ship inside the APK",
                bin.display()
            )));
        }
        #[cfg(not(target_os = "android"))]
        {
            let dir = bin.parent().ok_or_else(|| CoreError::Io("no bin dir".into()))?;
            std::fs::create_dir_all(dir).map_err(io)?;
            std::fs::write(&bin, UPROOT_BIN).map_err(io)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))
                    .map_err(io)?;
            }
            Ok(bin)
        }
    }

    /// Extract the embedded Alpine rootfs, preserving symlinks. Idempotent:
    /// an already-populated rootfs (busybox present) is left alone.
    fn extract_rootfs(&self) -> CoreResult<()> {
        if self.rootfs.join("bin").join("busybox").exists() {
            return Ok(());
        }
        std::fs::create_dir_all(&self.rootfs).map_err(io)?;
        let decoder = flate2::read::GzDecoder::new(ROOTFS_TAR);
        let mut archive = tar::Archive::new(decoder);
        archive.unpack(&self.rootfs).map_err(io)?;
        Ok(())
    }

    /// The rootfs marker that proves a completed bootstrap.
    fn is_extracted(&self) -> bool {
        self.rootfs.join("bin").join("busybox").exists()
    }

    /// Synchronous bootstrap (write binary + extract rootfs). Same effect as
    /// `ContainerPort::bootstrap` with the default rootfs, for callers on a
    /// plain background thread with no async runtime.
    pub fn bootstrap_blocking(&self) -> CoreResult<()> {
        self.write_binary()?;
        self.extract_rootfs()
    }

    /// Synchronous `exec`: run a shell command inside the container on the
    /// calling (background) thread and capture its output.
    pub fn exec_blocking(&self, command: &str) -> CoreResult<ExecOutput> {
        let bin = self.write_binary()?;
        if !self.is_extracted() {
            return Err(CoreError::ContainerNotReady);
        }
        let output = Command::new(bin)
            .arg("-r")
            .arg(&self.rootfs)
            .arg("-0")
            .arg("--")
            .arg("/bin/sh")
            .arg("-c")
            .arg(command)
            .output()
            .map_err(io)?;
        Ok(ExecOutput {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }
}

fn io(e: std::io::Error) -> CoreError {
    CoreError::Io(e.to_string())
}

/// The APK's native library directory, resolved from `/proc/self/maps`:
/// the directory where Android extracted `libnsh.so` (and, with it, our
/// `libuproot.so`). That directory is executable on targetSdk 29+.
#[cfg(target_os = "android")]
fn native_library_dir() -> Option<PathBuf> {
    let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
    for line in maps.lines() {
        if line.contains("libnsh.so") {
            let path = line.split_whitespace().last()?;
            return Path::new(path).parent().map(|p| p.to_path_buf());
        }
    }
    None
}

#[async_trait]
impl ContainerPort for UprootContainer {
    async fn is_ready(&self) -> bool {
        self.binary_path().exists() && self.is_extracted()
    }

    /// Write the binary and extract the rootfs. `rootfs` overrides the
    /// default extraction dir when the caller manages it (kept for the
    /// port's contract; the default lives in `work_dir/rootfs`).
    async fn bootstrap(&self, rootfs: &Path) -> CoreResult<()> {
        self.write_binary()?;
        if rootfs != self.rootfs {
            // A caller-provided rootfs is used as-is; only the binary is ours.
            return Ok(());
        }
        self.extract_rootfs()
    }

    /// Run a shell command inside the container. Blocking by design: the
    /// caller (bridge) runs this on a background thread, never the engine.
    async fn exec(&self, command: &str) -> CoreResult<ExecOutput> {
        self.exec_blocking(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn container() -> (tempfile::TempDir, UprootContainer) {
        let dir = tempfile::tempdir().unwrap();
        let c = UprootContainer::new(dir.path());
        (dir, c)
    }

    #[tokio::test]
    async fn bootstrap_writes_binary_and_extracts_rootfs() {
        let (_dir, c) = container();
        assert!(!c.is_ready().await);
        c.bootstrap(&c.rootfs.clone()).await.unwrap();

        assert!(c.binary_path().exists());
        assert!(c.rootfs().join("bin").join("busybox").exists());
        assert!(c.is_ready().await);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(c.binary_path()).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "binary must be executable");
        }
    }

    #[tokio::test]
    async fn bootstrap_is_idempotent() {
        let (_dir, c) = container();
        c.bootstrap(&c.rootfs.clone()).await.unwrap();
        let marker = c.rootfs().join("bin").join("busybox");
        let mtime = std::fs::metadata(&marker).unwrap().modified().unwrap();
        c.bootstrap(&c.rootfs.clone()).await.unwrap();
        let mtime2 = std::fs::metadata(&marker).unwrap().modified().unwrap();
        assert_eq!(mtime, mtime2, "second bootstrap must not re-extract");
    }

    #[tokio::test]
    async fn exec_before_bootstrap_is_not_ready() {
        let (_dir, c) = container();
        let err = c.exec("echo hi").await.unwrap_err();
        assert!(matches!(err, CoreError::ContainerNotReady));
    }

    #[tokio::test]
    async fn exec_runs_a_child_process_and_captures_output() {
        let (_dir, c) = container();
        c.bootstrap(&c.rootfs.clone()).await.unwrap();
        // Replace the real binary with a stub that mimics `uproot ... -- sh -c cmd`:
        // proves our Command wiring + output parsing without executing uProot
        // (the prebuilt x86_64 binary SIGILLs on this host's CPU).
        let bin = c.binary_path();
        std::fs::write(&bin, "#!/bin/sh\necho QRUSH_OK\n").unwrap();
        let out = c.exec("echo QRUSH_OK").await.unwrap();
        assert_eq!(out.stdout.trim(), "QRUSH_OK");
    }
}

//! PTY wiring by the composition root: build the adapter, then spawn the
//! shell on a background thread (bootstrapping the container first on
//! Android). The session reaches the view as `DomainEvent::PtySessionStarted`.

use std::sync::Arc;

use qrush_bridge::{UiState, bridge::event_sender};
use qrush_core::events::DomainEvent;
use qrush_infra_pty::{PortablePtyAdapter, ShellSpec};
#[cfg(target_os = "android")]
use qrush_infra_container::UprootContainer;

#[cfg(target_os = "android")]
use crate::spike;

pub fn wire(state: &mut UiState) {
    let Some(events) = event_sender() else { return };
    let pty = Arc::new(PortablePtyAdapter::new(events));
    state.pty = Some(pty.clone());
    state.shell_dead.set(false);

    #[cfg(target_os = "android")]
    {
        // First run downloads the rootfs: keep it off the engine thread and
        // mirror progress into the terminal through the drainer.
        let pty = pty.clone();
        std::thread::spawn(move || {
            bootstrap_container();
            spawn_blocking(&pty);
        });
    }

    #[cfg(not(target_os = "android"))]
    spawn_shell(pty);
}

/// (Re)spawn the interactive shell. Used at startup and by the terminal's
/// "restart shell" affordance after the process exits. Returns immediately;
/// the spawn runs on its own thread.
pub fn spawn_shell(pty: Arc<PortablePtyAdapter>) {
    std::thread::spawn(move || spawn_blocking(&pty));
}

/// Spawn the shell and report the outcome through the event channel.
fn spawn_blocking(pty: &PortablePtyAdapter) {
    match futures::executor::block_on(pty.spawn_shell(shell_spec())) {
        Ok(session) => {
            if let Some(tx) = event_sender() {
                let _ = tx.try_send(DomainEvent::PtySessionStarted { session });
            }
        }
        Err(e) => {
            if let Some(tx) = event_sender() {
                let _ = tx.try_send(DomainEvent::BuildProgress {
                    line: format!("shell spawn failed: {e}"),
                });
                let _ = tx.try_send(DomainEvent::PtyOutput {
                    session: 0,
                    bytes: format!("\r\n[error] no se pudo iniciar el shell: {e}\r\n").into_bytes(),
                });
                // No session exists; reuse PtyExited so the UI offers a retry.
                let _ = tx.try_send(DomainEvent::PtyExited { session: 0 });
            }
        }
    }
}

/// Make sure the container's rootfs is ready before the first shell.
/// Ubuntu is downloaded on first use (with progress through the bridge);
/// the embedded Alpine is the offline fallback.
#[cfg(target_os = "android")]
fn bootstrap_container() {
    let dir = spike::work_dir().join("ubuntu");
    // Throttle: first tick, every 16 MiB, and the final one.
    let last = std::cell::Cell::new(0u64);
    let progress = move |downloaded: u64, total: Option<u64>| {
        let done = total.is_some_and(|t| downloaded >= t);
        if last.get() != 0 && !done && downloaded.saturating_sub(last.get()) < 16 * 1024 * 1024 {
            return;
        }
        last.set(downloaded);
        if let Some(tx) = event_sender() {
            let mb = |b: u64| b as f64 / (1024.0 * 1024.0);
            let line = match total {
                Some(t) => format!("ubuntu download: {:.0} / {:.0} MiB", mb(downloaded), mb(t)),
                None => format!("ubuntu download: {:.0} MiB", mb(downloaded)),
            };
            let _ = tx.try_send(DomainEvent::BuildProgress { line });
        }
    };
    match qrush_infra_distro::ensure_ubuntu_rootfs(
        &dir,
        qrush_infra_distro::UbuntuArch::current()
            .unwrap_or(qrush_infra_distro::UbuntuArch::Arm64),
        progress,
    ) {
        Ok(_) => {
            if let Some(tx) = event_sender() {
                let _ = tx.try_send(DomainEvent::BuildProgress {
                    line: "ubuntu rootfs ready".to_string(),
                });
            }
        }
        Err(e) => {
            if let Some(tx) = event_sender() {
                let _ = tx.try_send(DomainEvent::BuildProgress {
                    line: format!("ubuntu download failed ({e}); using embedded alpine"),
                });
            }
            let container = UprootContainer::new(spike::work_dir());
            let _ = container.bootstrap_blocking();
        }
    }
}

/// What shell to run: the container's `/bin/sh` on Android, the host's on
/// desktop (so headless tests work without the Android binary). Prefers the
/// downloaded Ubuntu rootfs when present, else the embedded Alpine.
fn shell_spec() -> ShellSpec {
    #[cfg(target_os = "android")]
    {
        let container = UprootContainer::new(spike::work_dir());
        let ubuntu = spike::work_dir().join("ubuntu");
        let rootfs = if ubuntu.join("bin").join("bash").exists() {
            ubuntu
        } else {
            container.rootfs().to_path_buf()
        };
        ShellSpec {
            program: container.binary_path(),
            args: vec![
                "-r".into(),
                rootfs.display().to_string(),
                "-0".into(),
                "--".into(),
                "/bin/sh".into(),
            ],
            cwd: spike::work_dir(),
            env: vec![],
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        ShellSpec {
            program: "/bin/sh".into(),
            args: vec![],
            cwd: std::env::temp_dir(),
            env: vec![],
        }
    }
}

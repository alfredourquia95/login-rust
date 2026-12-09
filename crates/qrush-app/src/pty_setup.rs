//! PTY wiring by the composition root: build the adapter, then spawn the
//! shell on a background thread (bootstrapping the container first on
//! Android). The session reaches the view as `DomainEvent::PtySessionStarted`.

use std::sync::Arc;

use qrush_bridge::{UiState, bridge::event_sender};
use qrush_core::events::DomainEvent;
use qrush_core::ports::PtyPort;
use qrush_infra_pty::{PortablePtyAdapter, ShellSpec};
#[cfg(target_os = "android")]
use qrush_infra_container::UprootContainer;

use crate::spike;

pub fn wire(state: &mut UiState) {
    let Some(events) = event_sender() else { return };
    let pty = Arc::new(PortablePtyAdapter::new(events));
    state.pty = Some(pty.clone());

    std::thread::spawn(move || {
        #[cfg(target_os = "android")]
        bootstrap_container();

        match futures::executor::block_on(pty.spawn_shell(shell_spec())) {
            Ok(session) => {
                if let Some(tx) = event_sender() {
                    let _ = tx.try_send(DomainEvent::PtySessionStarted { session });
                }
                // Diagnostic: write a probe command into the PTY so we can
                // see whether the shell is alive and answering.
                let probe = b"echo QRUSH_SHELL_ALIVE\n".to_vec();
                futures::executor::block_on(async {
                    let _ = pty.write(session, &probe).await;
                });
            }
            Err(e) => {
                if let Some(tx) = event_sender() {
                    let _ = tx.try_send(DomainEvent::BuildProgress {
                        line: format!("shell spawn failed: {e}"),
                    });
                    let _ = tx.try_send(DomainEvent::PtyOutput {
                        session: 0,
                        bytes: format!("\r\n[error] shell spawn failed: {e}\r\n").into_bytes(),
                    });
                }
            }
        }
    });
}

/// Make sure the container's rootfs is ready before the first shell.
/// Ubuntu is downloaded on first use (with progress through the bridge);
/// the embedded Alpine is the offline fallback.
#[cfg(target_os = "android")]
fn bootstrap_container() {
    let dir = spike::work_dir().join("ubuntu");
    let progress = |downloaded: u64, total: Option<u64>| {
        if let Some(tx) = event_sender() {
            let _ = tx.try_send(DomainEvent::BuildProgress {
                line: format!("ubuntu download: {downloaded} / {} bytes", total.unwrap_or(0)),
            });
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

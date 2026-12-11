//! The uProot spike (R3), wired by the composition root.
//!
//! The view invokes `UiState::run_spike`; this module does the actual work
//! on a background thread (never the engine): bootstrap the container and
//! run `echo QRUSH_OK` inside it, reporting each step through the bridge.

use std::path::PathBuf;
use std::rc::Rc;

use qrush_bridge::{Shared, bridge::event_sender};
use qrush_core::events::DomainEvent;
use qrush_infra_container::UprootContainer;

/// The command the view calls. Returns immediately; the spike runs in the
/// background and reports through `DomainEvent::BuildProgress`.
pub fn runner() -> Rc<dyn Fn(&Shared)> {
    Rc::new(|state: &Shared| {
        state.log_spike("uProot spike: starting…");
        // The thread uses only the (Send) event channel, never the Rc
        // ViewModel: the engine drainer does the projection.
        std::thread::spawn(run);
    })
}

/// The app's private work dir. On Android this must be internal storage
/// (exec from the sdcard is blocked); NSH does not expose filesDir
/// publicly, so we use the well-known package path (verified writable) —
/// production will resolve it through JNI.
pub fn work_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        const PKG: &str = "com.alfredourquia.qrush";
        for candidate in [format!("/data/data/{PKG}"), format!("/data/user/0/{PKG}")] {
            let dir = PathBuf::from(candidate);
            if dir.exists() {
                return dir.join("uproot");
            }
        }
        PathBuf::from(format!("/data/data/{PKG}/uproot"))
    }
    #[cfg(not(target_os = "android"))]
    {
        std::env::temp_dir().join("qrush-uproot")
    }
}

fn emit(line: String) {
    if let Some(tx) = event_sender() {
        let _ = tx.try_send(DomainEvent::BuildProgress { line });
    }
}

fn run() {
    let dir = work_dir();
    emit(format!("work dir: {}", dir.display()));
    let container = UprootContainer::new(&dir);

    emit("bootstrap: writing uProot binary + extracting Alpine rootfs…".to_string());
    match container.bootstrap_blocking() {
        Ok(()) => emit("bootstrap: OK".to_string()),
        Err(e) => {
            emit(format!("bootstrap FAILED: {e}"));
            return;
        }
    }

    emit("exec: /bin/echo QRUSH_OK inside the container…".to_string());
    match container.exec_blocking("echo QRUSH_OK") {
        Ok(out) => {
            emit(format!("exit code: {:?}", out.code));
            if !out.stdout.trim().is_empty() {
                emit(format!("stdout: {}", out.stdout.trim()));
            }
            if !out.stderr.trim().is_empty() {
                emit(format!("stderr: {}", out.stderr.trim()));
            }
            if out.stdout.trim() == "QRUSH_OK" {
                let _ = event_sender().map(|tx| {
                    tx.try_send(DomainEvent::ContainerReady {
                        distro: "alpine".to_string(),
                    })
                });
            }
        }
        Err(e) => emit(format!("exec FAILED: {e}")),
    }
}

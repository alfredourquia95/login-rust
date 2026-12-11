//! Spike F0 (risk R1): the tokio <-> engine bridge.
//!
//! Background threads produce `DomainEvent`s on a bounded channel; a
//! drainer spawned on the NSH engine thread coalesces them and applies
//! projections to signals. Nothing heavy runs on the engine thread. The
//! PTY reader blocks on a full channel, which back-pressures the shell
//! instead of dropping output bytes.
//!
//! Phase 0 proves the path with a synthetic producer; Phase 1 replaces it
//! with the PTY/container adapters.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, bounded};
use nsh_core::prelude::*;
use qrush_core::events::DomainEvent;
use qrush_core::ports::PtyPort;
use qrush_infra_pty::PortablePtyAdapter;

use crate::state::UiState;

/// The current engine's event sender. Replaced on every `start`: a global
/// `OnceLock` would keep the FIRST engine's sender, and events produced on
/// later engines (the spike, every headless `open()`) would go to a dead
/// channel. The drainer is per-engine; this sender must be too.
static EVENTS: RwLock<Option<Sender<DomainEvent>>> = RwLock::new(None);

/// Where infrastructure adapters publish events. `try_send` only: a full
/// channel drops the event rather than stalling a producer.
pub fn event_sender() -> Option<Sender<DomainEvent>> {
    EVENTS.read().ok().and_then(|guard| guard.clone())
}

/// Starts the bridge for one engine. Called from the root component, so
/// every mounted app — the real one and each headless `open()` in the
/// tests — gets its own channel, producer and drainer. Not a global
/// `Once`: engines are independent, and the drainer must run under the
/// app's own owner.
pub fn start(state: &UiState) {
    let ticks = state.bridge_ticks;
    let spike_log = state.spike_log;
    let terminal_ref = state.terminal_ref;
    let terminal_size = state.terminal_size;
    let pty_session = state.pty_session;
    let shell_dead = state.shell_dead;
    let pty = state.pty.clone();
    let (tx, rx) = bounded::<DomainEvent>(256);
    if let Ok(mut guard) = EVENTS.write() {
        *guard = Some(tx.clone());
    }
    // Control event, emitted on the engine thread itself: separates
    // "the drainer runs" from "a background thread's event arrives".
    let _ = tx.try_send(DomainEvent::BuildProgress {
        line: "engine tick".to_string(),
    });
    spawn_producer(tx);
    spawn_drainer(
        rx,
        ticks,
        spike_log,
        terminal_ref,
        terminal_size,
        pty_session,
        shell_dead,
        pty,
    );
}

/// Synthetic background producer: stands in for PTY/git/LSP work until the
/// real adapters land. One startup event proves the path end to end; the
/// PTY becomes the real producer in Phase 1.
fn spawn_producer(tx: Sender<DomainEvent>) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        let _ = tx.try_send(DomainEvent::BuildProgress {
            line: "background tick 1".to_string(),
        });
    });
}

/// Engine-thread drainer: a `set_interval` callback coalesces whatever
/// arrived and updates the signal once per frame. No async task needed:
/// the engine owns the timer, the channel is only ever drained here.
fn spawn_drainer(
    rx: Receiver<DomainEvent>,
    ticks: Signal<u64>,
    spike_log: Signal<Vec<SharedString>>,
    terminal_ref: ComponentRef<nsh_base::Terminal>,
    terminal_size: Signal<Option<(u16, u16)>>,
    pty_session: Signal<Option<qrush_core::events::SessionId>>,
    shell_dead: Signal<bool>,
    pty: Option<Arc<PortablePtyAdapter>>,
) {
    set_interval(Duration::from_millis(16), move || {
        let mut drained = 0u64;
        while let Ok(event) = rx.try_recv() {
            drained += 1;
            match event {
                DomainEvent::BuildProgress { line } => {
                    push_log(&spike_log, line.clone());
                    // Before the first shell is up, the terminal is the only
                    // feedback the user has — mirror the bootstrap progress
                    // into it so the first run does not look frozen.
                    if pty_session.get().is_none() {
                        if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
                            api.write_bytes(format!("\x1b[90m› {line}\x1b[0m\r\n").as_bytes());
                        }
                    }
                }
                DomainEvent::ContainerReady { distro } => {
                    push_log(&spike_log, format!("container ready: {distro}"))
                }
                DomainEvent::PtySessionStarted { session } => {
                    // Fresh session: drop any bootstrap/exit noise from the
                    // previous one, then apply the size the terminal
                    // reported before the shell existed.
                    if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
                        api.reset();
                    }
                    pty_session.set(Some(session));
                    shell_dead.set(false);
                    if let (Some(pty), Some((cols, rows))) = (pty.clone(), terminal_size.get()) {
                        spawn(async move {
                            let _ = pty.resize(session, cols, rows).await;
                        });
                    }
                }
                DomainEvent::PtyExited { .. } => {
                    pty_session.set(None);
                    shell_dead.set(true);
                    if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
                        api.write_bytes(
                            b"\r\n\x1b[33m[shell terminada]\x1b[0m Pulsa \xe2\x80\x9cReiniciar\xe2\x80\x9d para volver a abrir el shell.\r\n",
                        );
                    }
                }
                DomainEvent::PtyOutput { bytes, .. } => {
                    // Project PTY output straight into the terminal emulator.
                    if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
                        api.write_bytes(&bytes);
                    }
                }
                _ => {}
            }
        }
        if drained > 0 {
            ticks.set(ticks.get() + drained);
        }
    });
}

/// Append a line to the spike log projection (capped at 200 lines).
fn push_log(spike_log: &Signal<Vec<SharedString>>, line: impl Into<SharedString>) {
    let mut lines = spike_log.get();
    lines.push(line.into());
    if lines.len() > 200 {
        let drop = lines.len() - 200;
        lines.drain(0..drop);
    }
    spike_log.set(lines);
}

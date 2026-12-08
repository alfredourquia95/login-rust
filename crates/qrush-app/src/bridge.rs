//! Spike F0 (risk R1): the tokio <-> engine bridge.
//!
//! Background threads produce `DomainEvent`s on a bounded channel; a
//! drainer spawned on the NSH engine thread coalesces them and applies
//! projections to signals. Nothing heavy runs on the engine thread, and a
//! full channel drops terminal-style output instead of blocking.
//!
//! Phase 0 proves the path with a synthetic producer; Phase 1 replaces it
//! with the PTY/container adapters.

use std::sync::{Once, OnceLock};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, bounded};
use nsh_core::prelude::*;
use qrush_core::events::DomainEvent;

use crate::state::UiState;

static EVENTS: OnceLock<Sender<DomainEvent>> = OnceLock::new();
static START: Once = Once::new();

/// Where infrastructure adapters publish events. `try_send` only: a full
/// channel drops the event rather than stalling a producer.
pub fn event_sender() -> Option<&'static Sender<DomainEvent>> {
    EVENTS.get()
}

/// Starts the bridge once per process. Called from the root component so
/// the drainer runs under the app's owner.
pub fn start(state: &UiState) {
    let ticks = state.bridge_ticks;
    START.call_once(move || {
        let (tx, rx) = bounded::<DomainEvent>(256);
        EVENTS.set(tx.clone()).ok();
        spawn_producer(tx);
        spawn_drainer(rx, ticks);
    });
}

/// Synthetic background producer: stands in for PTY/git/LSP work until the
/// real adapters land. Two BuildProgress events per second.
fn spawn_producer(tx: Sender<DomainEvent>) {
    std::thread::spawn(move || {
        let mut n = 0u64;
        loop {
            std::thread::sleep(Duration::from_millis(500));
            n += 1;
            let _ = tx.try_send(DomainEvent::BuildProgress {
                line: format!("background tick {n}"),
            });
        }
    });
}

/// Engine-thread drainer: coalesces whatever arrived, updates the signal
/// once per frame, and yields with `set_timeout` so the UI keeps 60 fps.
fn spawn_drainer(rx: Receiver<DomainEvent>, ticks: Signal<u64>) {
    spawn(async move {
        loop {
            let mut drained = 0u64;
            while let Ok(_event) = rx.try_recv() {
                drained += 1;
            }
            if drained > 0 {
                ticks.set(ticks.get() + drained);
            }
            set_timeout(Duration::from_millis(16), || {}).await;
        }
    });
}

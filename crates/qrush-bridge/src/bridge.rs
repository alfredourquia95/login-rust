//! Spike F0 (risk R1): the tokio <-> engine bridge.
//!
//! Background threads produce `DomainEvent`s on a bounded channel; a
//! drainer spawned on the NSH engine thread coalesces them and applies
//! projections to signals. Nothing heavy runs on the engine thread, and a
//! full channel drops terminal-style output instead of blocking.
//!
//! Phase 0 proves the path with a synthetic producer; Phase 1 replaces it
//! with the PTY/container adapters.

use std::sync::OnceLock;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, bounded};
use nsh_core::prelude::*;
use qrush_core::events::DomainEvent;

use crate::state::UiState;

static EVENTS: OnceLock<Sender<DomainEvent>> = OnceLock::new();

/// Where infrastructure adapters publish events. `try_send` only: a full
/// channel drops the event rather than stalling a producer.
pub fn event_sender() -> Option<&'static Sender<DomainEvent>> {
    EVENTS.get()
}

/// Starts the bridge for one engine. Called from the root component, so
/// every mounted app — the real one and each headless `open()` in the
/// tests — gets its own channel, producer and drainer. Not a global
/// `Once`: engines are independent, and the drainer must run under the
/// app's own owner.
pub fn start(state: &UiState) {
    let ticks = state.bridge_ticks;
    let (tx, rx) = bounded::<DomainEvent>(256);
    EVENTS.set(tx.clone()).ok();
    // Control event, emitted on the engine thread itself: separates
    // "the drainer runs" from "a background thread's event arrives".
    let _ = tx.try_send(DomainEvent::BuildProgress {
        line: "engine tick".to_string(),
    });
    spawn_producer(tx);
    spawn_drainer(rx, ticks);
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
fn spawn_drainer(rx: Receiver<DomainEvent>, ticks: Signal<u64>) {
    set_interval(Duration::from_millis(16), move || {
        let mut drained = 0u64;
        while let Ok(_event) = rx.try_recv() {
            drained += 1;
        }
        if drained > 0 {
            ticks.set(ticks.get() + drained);
        }
    });
}

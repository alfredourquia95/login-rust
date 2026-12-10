//! Generic interactive PTY sessions backed by `portable-pty`.
//!
//! This adapter knows nothing about uProot, NSH, or UI code. The composition
//! root describes the process with [`ShellSpec`] and supplies a **bounded**
//! `crossbeam_channel::Sender<DomainEvent>`. Each session has one reader
//! thread; every read chunk is sent as `DomainEvent::PtyOutput` for the app
//! bridge to drain. A full channel applies backpressure to that reader thread.

use std::collections::HashMap;
use std::fmt::Display;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use async_trait::async_trait;
use crossbeam_channel::Sender;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use qrush_core::error::{CoreError, CoreResult};
use qrush_core::events::{DomainEvent, SessionId};
use qrush_core::ports::PtyPort;

/// Everything needed to launch a shell or another interactive process.
///
/// `env` entries override variables inherited from the current process. The
/// composition root can therefore point `program` at uProot and supply its
/// arguments without making this crate depend on the container adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
}

struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}

impl Session {
    fn terminate(&mut self) -> CoreResult<()> {
        if self
            .child
            .try_wait()
            .map_err(|e| io_error("failed to poll PTY child", e))?
            .is_some()
        {
            return Ok(());
        }

        if let Err(error) = self.child.kill() {
            // The child may have exited between try_wait and kill. Polling a
            // second time makes close reliable in that race.
            if self
                .child
                .try_wait()
                .map_err(|e| io_error("failed to poll PTY child after kill", e))?
                .is_none()
            {
                return Err(io_error("failed to kill PTY child", error));
            }
            return Ok(());
        }

        self.child
            .wait()
            .map_err(|e| io_error("failed to reap PTY child", e))?;
        Ok(())
    }
}

/// A multi-session [`PtyPort`] implementation using the native system PTY.
///
/// Construct it with a bounded event sender, for example
/// `crossbeam_channel::bounded(256)`. Session operations perform blocking OS
/// calls and belong on a background thread, never on the UI/engine thread.
pub struct PortablePtyAdapter {
    events: Sender<DomainEvent>,
    sessions: Mutex<HashMap<SessionId, Session>>,
    next_session: AtomicU64,
}

impl PortablePtyAdapter {
    /// Creates an adapter that publishes PTY output to `events`.
    ///
    /// The caller owns the matching receiver and is responsible for draining
    /// it. Passing an unbounded sender is possible at the type level, but a
    /// bounded sender is required by the app's backpressure design.
    pub fn new(events: Sender<DomainEvent>) -> Self {
        Self {
            events,
            sessions: Mutex::new(HashMap::new()),
            next_session: AtomicU64::new(1),
        }
    }

    /// Spawns the exact process described by `spec` at an initial size of
    /// 80x24. Use [`PtyPort::resize`] to match the terminal view afterwards.
    pub async fn spawn_shell(&self, spec: ShellSpec) -> CoreResult<SessionId> {
        self.spawn(spec)
    }

    fn spawn(&self, spec: ShellSpec) -> CoreResult<SessionId> {
        let pair = native_pty_system()
            .openpty(PtySize::default())
            .map_err(|e| io_error("failed to open PTY", e))?;

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| io_error("failed to clone PTY reader", e))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| io_error("failed to open PTY writer", e))?;

        let mut command = CommandBuilder::new(&spec.program);
        command.args(&spec.args);
        command.cwd(&spec.cwd);
        for (key, value) in &spec.env {
            command.env(key, value);
        }

        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|e| io_error("failed to spawn PTY child", e))?;
        // Keeping the slave open here would prevent the reader from seeing
        // EOF when the child exits.
        drop(pair.slave);

        let session = self.next_session.fetch_add(1, Ordering::Relaxed);
        let events = self.events.clone();
        let reader_thread = thread::Builder::new()
            .name(format!("qrush-pty-{session}"))
            .spawn(move || read_output(session, &mut reader, events));

        let mut session_state = Session {
            master: pair.master,
            writer,
            child,
        };

        match reader_thread {
            Ok(handle) => {
                // The reader owns its resources and shuts down on EOF, a
                // disconnected event receiver, or a PTY read error.
                drop(handle);
            }
            Err(error) => {
                let _ = session_state.terminate();
                return Err(io_error("failed to start PTY reader thread", error));
            }
        }

        let mut sessions = match self.sessions.lock() {
            Ok(sessions) => sessions,
            Err(_) => {
                let _ = session_state.terminate();
                return Err(CoreError::Io("PTY session lock poisoned".into()));
            }
        };
        sessions.insert(session, session_state);
        Ok(session)
    }

    fn unknown_session(session: SessionId) -> CoreError {
        CoreError::Io(format!("PTY session {session} is not open"))
    }
}

fn read_output(session: SessionId, reader: &mut dyn Read, events: Sender<DomainEvent>) {
    let mut buffer = [0_u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                let event = DomainEvent::PtyOutput {
                    session,
                    bytes: buffer[..count].to_vec(),
                };
                if events.send(event).is_err() {
                    break;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            // Unix PTYs commonly report EIO when the slave closes. Both that
            // case and other terminal read errors end this session's stream.
            Err(_) => break,
        }
    }
    let _ = events.send(DomainEvent::PtyExited { session });
}

fn io_error(context: &str, error: impl Display) -> CoreError {
    CoreError::Io(format!("{context}: {error}"))
}

#[async_trait]
impl PtyPort for PortablePtyAdapter {
    /// Compatibility with the current core port: run `command` through the
    /// host's `/bin/sh -c`. Container-backed shells should use the inherent
    /// `spawn_shell(ShellSpec)` method so no container dependency leaks here.
    async fn spawn_shell(&self, command: &str) -> CoreResult<SessionId> {
        self.spawn(ShellSpec {
            program: PathBuf::from("/bin/sh"),
            args: vec!["-c".into(), command.into()],
            cwd: PathBuf::from("/"),
            env: Vec::new(),
        })
    }

    async fn write(&self, session: SessionId, data: &[u8]) -> CoreResult<()> {
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| CoreError::Io("PTY session lock poisoned".into()))?;
        let state = sessions
            .get_mut(&session)
            .ok_or_else(|| Self::unknown_session(session))?;
        state
            .writer
            .write_all(data)
            .map_err(|e| io_error("failed to write to PTY", e))?;
        state
            .writer
            .flush()
            .map_err(|e| io_error("failed to flush PTY input", e))
    }

    async fn resize(&self, session: SessionId, cols: u16, rows: u16) -> CoreResult<()> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| CoreError::Io("PTY session lock poisoned".into()))?;
        let state = sessions
            .get(&session)
            .ok_or_else(|| Self::unknown_session(session))?;
        state
            .master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| io_error("failed to resize PTY", e))
    }

    async fn close(&self, session: SessionId) -> CoreResult<()> {
        let mut state = self
            .sessions
            .lock()
            .map_err(|_| CoreError::Io("PTY session lock poisoned".into()))?
            .remove(&session)
            .ok_or_else(|| Self::unknown_session(session))?;
        state.terminate()
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::time::{Duration, Instant};

    use crossbeam_channel::{Receiver, RecvTimeoutError, bounded};

    use super::*;

    fn wait_for_output(
        receiver: &Receiver<DomainEvent>,
        session: SessionId,
        predicate: impl Fn(&str) -> bool,
    ) -> String {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut output = Vec::new();

        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            match receiver.recv_timeout(remaining) {
                Ok(DomainEvent::PtyOutput {
                    session: event_session,
                    bytes,
                }) if event_session == session => {
                    output.extend_from_slice(&bytes);
                    let text = String::from_utf8_lossy(&output);
                    if predicate(&text) {
                        return text.into_owned();
                    }
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("PTY event channel disconnected; output: {output:?}")
                }
            }
        }

        panic!(
            "timed out waiting for PTY output; received: {}",
            String::from_utf8_lossy(&output)
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn host_shell_echoes_env_and_honors_resize() {
        let (events, receiver) = bounded(64);
        let pty = PortablePtyAdapter::new(events);
        let cwd = tempfile::tempdir().unwrap();
        let session = pty
            .spawn_shell(ShellSpec {
                program: PathBuf::from("/bin/sh"),
                args: Vec::new(),
                cwd: cwd.path().to_path_buf(),
                env: vec![("QRUSH_PTY_TEST".into(), "env-ok".into())],
            })
            .await
            .unwrap();

        PtyPort::write(&pty, session, b"echo QRUSH_PTY_OK:$QRUSH_PTY_TEST\n")
            .await
            .unwrap();
        let output = wait_for_output(&receiver, session, |text| {
            text.contains("QRUSH_PTY_OK:env-ok")
        });
        assert!(output.contains("QRUSH_PTY_OK:env-ok"));

        PtyPort::resize(&pty, session, 120, 40).await.unwrap();
        PtyPort::write(&pty, session, b"stty size\n").await.unwrap();
        wait_for_output(&receiver, session, |text| {
            text.lines().any(|line| line.trim() == "40 120")
        });

        PtyPort::close(&pty, session).await.unwrap();
        assert!(
            PtyPort::write(&pty, session, b"echo closed\n")
                .await
                .is_err()
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn core_port_command_spawns_through_host_sh() {
        let (events, receiver) = bounded(16);
        let pty = PortablePtyAdapter::new(events);
        let session = PtyPort::spawn_shell(&pty, "echo QRUSH_PTY_TRAIT_OK")
            .await
            .unwrap();

        wait_for_output(&receiver, session, |text| {
            text.contains("QRUSH_PTY_TRAIT_OK")
        });
        PtyPort::close(&pty, session).await.unwrap();
    }
}

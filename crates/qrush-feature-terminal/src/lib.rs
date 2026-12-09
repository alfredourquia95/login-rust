//! Bottom terminal panel: an interactive PTY session (the container shell
//! on Android, the host shell on desktop). The bridge writes program output
//! into the emulator; this view only forwards input and resize events.

use nsh_base::{TerminalEvent, terminal};
use nsh_core::prelude::*;
use qrush_core::ports::PtyPort;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::X;
use qrush_ui::keyboard::extended_keyboard_bar;
use qrush_ui::tokens;

pub fn terminal_panel(state: &Shared) -> impl IntoElement {
    let visible = state.terminal_visible;
    let terminal_ref = state.terminal_ref;

    // Force keyboard focus on mount: without it the hidden input never
    // opens the soft keyboard on Android and the terminal looks dead.
    effect(move || {
        if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
            api.focus();
        }
    });

    let on_data = {
        let state = state.clone();
        move |data: &SharedString| {
            // Diagnostic counter: proves the terminal's on_data fires.
            state.input_count.set(state.input_count.get() + 1);
            if let (Some(pty), Some(session)) = (state.pty.clone(), state.pty_session.get()) {
                let bytes = data.as_bytes().to_vec();
                spawn(async move {
                    let _ = pty.write(session, &bytes).await;
                });
            }
        }
    };

    let on_resize = {
        let state = state.clone();
        move |event: &TerminalEvent| {
            if let TerminalEvent::Resize(cols, rows) = event {
                let (cols, rows) = (*cols, *rows);
                if let (Some(pty), Some(session)) = (state.pty.clone(), state.pty_session.get()) {
                    spawn(async move {
                        let _ = pty.resize(session, cols as u16, rows as u16).await;
                    });
                }
            }
        }
    };

    view()
        .flex_1()
        .flex_col()
        .border_t_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::editor_bg())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px_3()
                .h_9()
                .child(
                    text("TERMINAL")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                )
                .child(dynamic({
                    let session = state.pty_session;
                    let input_count = state.input_count;
                    move || {
                        let label = match session.get() {
                            Some(id) => format!("session {id} / keys {}", input_count.get()),
                            None => "no session".to_string(),
                        };
                        text(label).text_xs().text_color(|| tokens::muted_foreground())
                    }
                }))
                .child(icon_button(
                    X,
                    "Hide terminal",
                    || false,
                    move || visible.set(false),
                )),
        )
        .child(
            terminal()
                .component_ref(&terminal_ref)
                .accessibility_label("Terminal")
                .cursor_class("bg-foreground/60")
                .send_composing(true)
                .on_data(on_data)
                .on_resize(on_resize)
                .flex_1(),
        )
        .on_press({
            let terminal_ref = state.terminal_ref;
            move |_: &PressEvent| {
                // Also focus on every tap: the terminal's internal on_press
                // is not reliable on Android.
                if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
                    api.focus();
                }
            }
        })
        .child(extended_keyboard_bar({
            let state = state.clone();
            move |seq: &str| {
                if let (Some(pty), Some(session)) = (state.pty.clone(), state.pty_session.get()) {
                    let bytes = seq.as_bytes().to_vec();
                    spawn(async move {
                        let _ = pty.write(session, &bytes).await;
                    });
                }
            }
        }))
}

/// The shell-facing panel: implements the `Panel` contract so the shell
/// can compose this feature by id, without knowing its concrete type.
pub struct TerminalPanel;

impl Panel for TerminalPanel {
    fn id(&self) -> &'static str { "terminal" }
    fn title(&self) -> &'static str { "Terminal" }
    fn render(&self, state: &Shared) -> AnyElement {
        terminal_panel(state).into_element()
    }
}

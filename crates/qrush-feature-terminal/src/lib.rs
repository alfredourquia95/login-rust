//! Bottom terminal panel: an interactive PTY session (the container shell
//! on Android, the host shell on desktop). The bridge writes program output
//! into the emulator; this view only forwards input and resize events.

use qrush_ui::controls::{button, terminal, TerminalEvent};
use nsh_core::prelude::*;
use qrush_core::ports::PtyPort;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::{Shared, TerminalLayout, WorkspaceCommand};
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::X;
use qrush_ui::keyboard::{StickyModifier, apply_sticky_modifier, extended_keyboard_bar};
use qrush_ui::tokens;

fn layout_button(state: &Shared, layout: TerminalLayout, label: &'static str) -> impl IntoElement {
    let current = state.terminal_layout;
    let st = state.clone();
    button()
        .on_press(move || {
            st.workspace_command(WorkspaceCommand::SetTerminalLayout(layout));
        })
        .accessibility_label(format!("Terminal layout {label}"))
        .h(px(40.0))
        .px_3()
        .rounded_md()
        .bg(move || {
            if current.get() == layout {
                tokens::accent()
            } else {
                tokens::sidebar()
            }
        })
        .child(text(label).text_xs().text_color(move || {
            if current.get() == layout {
                tokens::foreground()
            } else {
                tokens::muted_foreground()
            }
        }))
}

pub fn terminal_panel(state: &Shared) -> impl IntoElement {
    let visible = state.terminal_visible;
    let terminal_ref = state.terminal_ref;
    let shell_dead = state.shell_dead;
    // Title reported by the program running in the shell (OSC 0/2).
    let title = signal(Option::<SharedString>::None);
    // Sticky Ctrl/Alt shared by the bar and the system keyboard: the next
    // key from either source consumes the armed modifier.
    let sticky = signal(None::<StickyModifier>);
    let st_close = state.clone();
    let st_focus = state.clone();

    // Focus follows visibility: hiding dismisses the keyboard and clears
    // core focus; showing re-focuses the input once the commit that
    // re-shows the view has gone out (Android ignores a focus request for
    // a view that is still invisible). `was_visible` starts false so the
    // initial show (the panel starts visible) also takes the show path.
    let was_visible = std::cell::Cell::new(false);
    let resize_ctx = state.clone();
    effect(move || {
        let show = visible.get();
        let previous = was_visible.replace(show);
        if previous == show {
            return;
        }
        if show {
            let focus_ref = terminal_ref;
            let resize_ctx = resize_ctx.clone();
            after_answer(move || {
                if let Some(api) = focus_ref.api::<nsh_base::TerminalApi>() {
                    api.focus();
                }
                // Nudge full-screen apps into repainting: Linux/Android
                // deliver SIGWINCH even for an unchanged size. Keeps
                // scrollback (kept by the emulator) and TUI state intact
                // without replaying output bytes.
                if let (Some(pty), Some((cols, rows)), Some(session)) = (
                    resize_ctx.pty.clone(),
                    resize_ctx.terminal_size.get(),
                    resize_ctx.pty_session.get(),
                ) {
                    spawn(async move {
                        let _ = pty.resize(session, cols, rows).await;
                    });
                }
            });
        } else {
            dismiss_keyboard();
        }
    });

    let on_data = {
        let state = state.clone();
        move |data: &SharedString| {
            let input = apply_sticky_modifier(data.as_str(), sticky);
            if let (Some(pty), Some(session)) = (state.pty.clone(), state.pty_session.get()) {
                let bytes = input.into_bytes();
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
                if *cols == 0 || *rows == 0 {
                    // Collapsing the panel can report a zero-sized view; a
                    // zero PTY is never useful and would corrupt line discipline.
                    return;
                }
                let (cols, rows) = (*cols as u16, *rows as u16);
                // Remember it even without a live session: the bridge
                // applies it when a new shell is spawned.
                state.terminal_size.set(Some((cols, rows)));
                if let (Some(pty), Some(session)) = (state.pty.clone(), state.pty_session.get()) {
                    spawn(async move {
                        let _ = pty.resize(session, cols, rows).await;
                    });
                }
            }
        }
    };

    view()
        .flex_1()
        .flex_col()
        .border_color(|| tokens::border())
        .bg(|| tokens::editor_bg())
        .on_focus(move || st_focus.focus_panel(SharedString::from("terminal:main")))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px_3()
                .h(px(48.0))
                .child(dynamic({
                    let title = title.clone();
                    move || {
                        let label = match title.get() {
                            Some(t) if !t.is_empty() => {
                                let truncated: String = t.chars().take(48).collect();
                                format!("TERMINAL — {truncated}")
                            }
                            _ => "TERMINAL".to_string(),
                        };
                        text(label)
                            .text_xs()
                            .text_color(|| tokens::muted_foreground())
                    }
                }))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(layout_button(state, TerminalLayout::Side, "Lateral"))
                        .child(layout_button(state, TerminalLayout::Half, "50%"))
                        .child(layout_button(state, TerminalLayout::Full, "100%"))
                        .child(icon_button(
                            X,
                            "Hide terminal",
                            || false,
                            move || {
                                st_close.workspace_command(WorkspaceCommand::ClosePanel(
                                    SharedString::from("terminal:main"),
                                ));
                            },
                        )),
                ),
        )
        .child(dynamic({
            let restart = state.shell_restart;
            move || {
                if !shell_dead.get() {
                    return None;
                }
                Some(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px_3()
                        .py_1()
                        .bg(|| tokens::accent())
                        .border_b_1()
                        .border_color(|| tokens::border())
                        .child(
                            text("La sesión del shell terminó")
                                .text_xs()
                                .text_color(|| tokens::foreground()),
                        )
                        .child(
                            button()
                                .on_press(move || restart.update(|n| *n += 1))
                                .accessibility_label("Reiniciar shell")
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(|| tokens::sidebar())
                                .child(
                                    text("Reiniciar")
                                        .text_xs()
                                        .text_color(|| tokens::foreground()),
                                ),
                        )
                        .into_element(),
                )
            }
        }))
        .child(
            terminal()
                .component_ref(&terminal_ref)
                .accessibility_label("Terminal")
                .cursor_class("bg-foreground/60")
                .bg(|| tokens::editor_bg())
                .scrollback(5000)
                .on_data(on_data)
                .on_resize(on_resize)
                .on_title_change({
                    let title = title.clone();
                    move |t: &SharedString| title.set(Some(t.clone()))
                })
                .flex_1(),
        )
        .on_press({
            let terminal_ref = state.terminal_ref;
            move |_: &PressEvent| {
                // Fallback: tapping the terminal re-requests focus, in case
                // the soft keyboard was closed by something else.
                if let Some(api) = terminal_ref.api::<nsh_base::TerminalApi>() {
                    api.focus();
                }
            }
        })
        .child(extended_keyboard_bar(sticky, {
            let state = state.clone();
            let bar_ref = state.terminal_ref;
            move |seq: &str| {
                if let (Some(pty), Some(session)) = (state.pty.clone(), state.pty_session.get()) {
                    let bytes = seq.as_bytes().to_vec();
                    spawn(async move {
                        let _ = pty.write(session, &bytes).await;
                    });
                }
                // The bar types behind the IME's back: drop any pending
                // composition so the keyboard does not re-send stale text
                // afterwards (NSH's contract for key bars).
                if let Some(api) = bar_ref.api::<nsh_base::TerminalApi>() {
                    api.clear_input();
                }
            }
        }))
}

/// The shell-facing panel: implements the `Panel` contract so the shell
/// can compose this feature by id, without knowing its concrete type.
pub struct TerminalPanel;

impl Panel for TerminalPanel {
    fn id(&self) -> &'static str {
        "terminal:main"
    }
    fn title(&self) -> &'static str {
        "Terminal"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        terminal_panel(state).into_element()
    }
}

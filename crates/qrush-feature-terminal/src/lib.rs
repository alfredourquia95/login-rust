//! Bottom terminal panel. Phase 0 renders the terminal view; Phase 1
//! wires it to the container PTY through the bridge.

use nsh_base::terminal;
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::X;
use qrush_ui::tokens;

pub fn terminal_panel(state: &Shared) -> impl IntoElement {
    let visible = state.terminal_visible;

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
                .child(icon_button(
                    X,
                    "Hide terminal",
                    || false,
                    move || visible.set(false),
                )),
        )
        .child(
            terminal()
                .accessibility_label("Terminal")
                .cursor_class("bg-foreground/60")
                .on_data(|_data: &SharedString| {
                    // Phase 1: forward to the container PTY via the bridge.
                })
                .flex_1(),
        )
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

//! Command palette stub: centered ~560dp overlay with fuzzy-ish filter.
//! Phase 1 replaces the internals with `nsh_base::command` (groups,
//! shortcuts, keyboard navigation).

use nsh_base::{button, input};
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::{Shared, TerminalLayout, WorkspaceCommand};
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::X;
use qrush_ui::tokens;

struct CommandSpec {
    label: &'static str,
    action: fn(&Shared),
}

fn toggle_terminal(state: &Shared) {
    if state.terminal_visible.get() {
        state.workspace_command(WorkspaceCommand::ClosePanel(SharedString::from(
            "terminal:main",
        )));
    } else {
        state.open_panel(SharedString::from("terminal:main"));
    }
}

fn close_editor(state: &Shared) {
    if let Some(id) = state.active_file.get() {
        state.close_file(&id);
    }
}

fn show_explorer(state: &Shared) {
    state.activity.set(qrush_bridge::state::Activity::Explorer);
    state.open_panel(SharedString::from("explorer:main"));
}

fn preset_one(state: &Shared) {
    state.workspace_command(WorkspaceCommand::ApplyPreset(1));
}

fn preset_two(state: &Shared) {
    state.workspace_command(WorkspaceCommand::ApplyPreset(2));
}

fn preset_three(state: &Shared) {
    state.workspace_command(WorkspaceCommand::ApplyPreset(3));
}

fn split_editor(state: &Shared) {
    state.workspace_command(WorkspaceCommand::ToggleSplitEditor);
}

fn swap_editors(state: &Shared) {
    state.workspace_command(WorkspaceCommand::SwapEditors);
}

fn terminal_side(state: &Shared) {
    state.workspace_command(WorkspaceCommand::SetTerminalLayout(TerminalLayout::Side));
}

fn terminal_half(state: &Shared) {
    state.workspace_command(WorkspaceCommand::SetTerminalLayout(TerminalLayout::Half));
}

fn terminal_full(state: &Shared) {
    state.workspace_command(WorkspaceCommand::SetTerminalLayout(TerminalLayout::Full));
}

fn open_settings(state: &Shared) {
    state.open_panel(SharedString::from("settings:main"));
}

const COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        label: "View: Toggle Terminal",
        action: toggle_terminal,
    },
    CommandSpec {
        label: "View: Close Editor",
        action: close_editor,
    },
    CommandSpec {
        label: "View: Show Explorer",
        action: show_explorer,
    },
    CommandSpec {
        label: "Workspace: Preset 1 — Enfoque",
        action: preset_one,
    },
    CommandSpec {
        label: "Workspace: Preset 2 — Editor + Terminal",
        action: preset_two,
    },
    CommandSpec {
        label: "Workspace: Preset 3 — Completo",
        action: preset_three,
    },
    CommandSpec {
        label: "Editor: Toggle Split",
        action: split_editor,
    },
    CommandSpec {
        label: "Editor: Swap Primary and Secondary",
        action: swap_editors,
    },
    CommandSpec {
        label: "Terminal: Layout Lateral",
        action: terminal_side,
    },
    CommandSpec {
        label: "Terminal: Layout 50%",
        action: terminal_half,
    },
    CommandSpec {
        label: "Terminal: Layout 100%",
        action: terminal_full,
    },
    CommandSpec {
        label: "Preferences: Open Settings",
        action: open_settings,
    },
];

pub fn command_palette(state: &Shared) -> impl IntoElement {
    let query = signal(String::new());
    let st = state.clone();

    view()
        .absolute()
        .w_full()
        .h_full()
        .z_index(50)
        .items_center()
        .justify_center()
        .child(
            view()
                .w_full()
                .max_w(px(560.0))
                .flex_col()
                .rounded_lg()
                .border_1()
                .border_color(|| tokens::border())
                .bg(|| nsh_base::theme().popover)
                .shadow_2xl()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .p_2()
                        .border_b_1()
                        .border_color(|| tokens::border())
                        .child(
                            input()
                                .value(move || query.get())
                                .on_change(move |t: &str| query.set(t.to_string()))
                                .placeholder("Type a command")
                                .text_sm()
                                .h_9()
                                .px_2()
                                .flex_1()
                                .rounded_md()
                                .border_1()
                                .border_color(|| tokens::border())
                                .bg(|| tokens::background()),
                        )
                        .child(icon_button(X, "Close palette", || false, {
                            let st = state.clone();
                            move || st.palette_open.set(false)
                        })),
                )
                .child(dynamic(move || {
                    let q = query.get().to_lowercase();
                    let filtered: Vec<&CommandSpec> = COMMANDS
                        .iter()
                        .filter(|c| c.label.to_lowercase().contains(&q))
                        .collect();
                    view()
                        .flex_col()
                        .p_1()
                        .children(filtered.into_iter().map(|cmd| {
                            let st = st.clone();
                            button()
                                .on_press(move || {
                                    (cmd.action)(&st);
                                    st.palette_open.set(false);
                                })
                                .accessibility_label(cmd.label)
                                .h_10()
                                .px_3()
                                .rounded_md()
                                .child(
                                    text(cmd.label)
                                        .text_sm()
                                        .text_color(|| tokens::foreground()),
                                )
                                .into_element()
                        }))
                })),
        )
}

/// The shell-facing panel. Visibility is handled here (not in the shell):
/// the overlay only draws when `palette_open` is set.
pub struct PalettePanel;

impl Panel for PalettePanel {
    fn id(&self) -> &'static str {
        "palette"
    }
    fn title(&self) -> &'static str {
        "Command Palette"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        let palette_open = state.palette_open;
        let st = state.clone();
        dynamic(move || {
            if palette_open.get() {
                Some(command_palette(&st).into_element())
            } else {
                None
            }
        })
        .into_element()
    }
}

//! The QRUSH shell: VS Code layout, composed **by interface**.
//!
//! This file knows two things only: the layout (which `id` goes where) and
//! the `Panel` contract. It has no idea which crates implement the panels,
//! so a UI reorganization edits this file and nothing else.

use nsh_base::{h_resizable, resizable_panel, v_resizable};
use nsh_core::prelude::*;
use qrush_bridge::{Panel, Shared, UiState};
use qrush_ui::tokens;

/// Render one registered panel by id, or an empty slot if it is not
/// registered (a feature can be removed without breaking the layout).
fn slot(panels: &[Box<dyn Panel>], id: &str, state: &Shared) -> AnyElement {
    panels
        .iter()
        .find(|p| p.id() == id)
        .map(|p| p.render(state))
        .unwrap_or_else(|| view().into_element())
}

pub fn ide_shell(state: UiState, panels: Vec<Box<dyn Panel>>) -> impl IntoElement {
    let state = state.shared();
    let terminal_visible = state.terminal_visible;

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::background())
        .text_color(|| tokens::foreground())
        .child(
            view()
                .flex_row()
                .flex_1()
                .child(slot(&panels, "activitybar", &state))
                .child(
                    v_resizable()
                        .flex_1()
                        .handle_style(|s| s.bg(|| tokens::border()))
                        .handle_accessibility_label("Resize the terminal panel")
                        .child(
                            resizable_panel().child(
                                h_resizable()
                                    .handle_style(|s| s.bg(|| tokens::border()))
                                    .handle_accessibility_label("Resize the sidebar")
                                    .child(
                                        resizable_panel()
                                            .size(px(280.0))
                                            .size_range(px(240.0)..px(360.0))
                                            .child(slot(&panels, "sidebar", &state)),
                                    )
                                    .child(resizable_panel().child(slot(&panels, "editor", &state))),
                            ),
                        )
                        .child(
                            resizable_panel()
                                .size(px(220.0))
                                .size_range(px(120.0)..px(480.0))
                                .visible(move || terminal_visible.get())
                                .child(slot(&panels, "terminal", &state)),
                        ),
                ),
        )
        .child(slot(&panels, "statusbar", &state))
        .child(slot(&panels, "palette", &state))
}

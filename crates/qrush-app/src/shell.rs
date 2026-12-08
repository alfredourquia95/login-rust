//! The QRUSH shell: VS Code layout.
//!
//! ActivityBar | resizable sidebar | editor pane, a resizable terminal
//! below, a 24dp status bar, and the command palette overlay. On Android
//! the same layout runs full screen; touch targets are 48dp.

use nsh_base::{h_resizable, resizable_panel, v_resizable};
use nsh_core::prelude::*;

use qrush_bridge::state::UiState;
use qrush_feature_activitybar::activity_bar;
use qrush_feature_editor::editor_pane;
use qrush_feature_explorer::side_bar;
use qrush_feature_palette::command_palette;
use qrush_feature_statusbar::status_bar;
use qrush_feature_terminal::terminal_panel;
use qrush_ui::tokens;

pub fn ide_shell(state: UiState) -> impl IntoElement {
    let state = state.shared();
    let terminal_visible = state.terminal_visible;
    let palette_open = state.palette_open;

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::background())
        .text_color(|| tokens::foreground())
        .child(
            view()
                .flex_row()
                .flex_1()
                .child(activity_bar(&state))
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
                                            .child(side_bar(&state)),
                                    )
                                    .child(resizable_panel().child(editor_pane(&state))),
                            ),
                        )
                        .child(
                            resizable_panel()
                                .size(px(220.0))
                                .size_range(px(120.0)..px(480.0))
                                .visible(move || terminal_visible.get())
                                .child(terminal_panel(&state)),
                        ),
                ),
        )
        .child(status_bar(&state))
        .child(dynamic(move || {
            if palette_open.get() {
                Some(command_palette(&state).into_element())
            } else {
                None
            }
        }))
}

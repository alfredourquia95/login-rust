//! Bottom and right panels: a `Terminal` view, demo problems and outline.

use nsh_base::terminal;
use nsh_core::prelude::*;

use crate::ui::panel::{panel_body, panel_header};
use crate::ui::tokens;

pub fn terminal_panel() -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .child(panel_header("Terminal", view().flex_row()))
        .child(panel_body(
            terminal()
                .accessibility_label("Terminal")
                .cursor_class("bg-foreground/60")
                .on_data(|_data: &SharedString| {
                    // A real process gets wired here later; for now the
                    // terminal is the visual shell of the IDE.
                })
                .flex_1()
                .bg(|| tokens::editor_bg()),
        ))
}

/// Problems panel: a static list of demo diagnostics for now.
pub fn problems_panel() -> impl IntoElement {
    let rows = vec![
        ("warning", "src/ide.rs", "unused import"),
        ("error", "src/main.rs", "expected `;`"),
    ];
    view()
        .flex_1()
        .flex_col()
        .child(panel_header("Problems", view().flex_row()))
        .child(panel_body(
            view()
                .flex_col()
                .p_2()
                .gap_1()
                .children(rows.into_iter().map(|(kind, file, msg)| {
                    view()
                        .flex_row()
                        .gap_2()
                        .items_center()
                        .px_2()
                        .h_7()
                        .rounded_md()
                        .child(text(kind).text_xs().text_color(|| tokens::muted_foreground()))
                        .child(text(file).text_sm().text_color(|| tokens::foreground()))
                        .child(text(msg).text_sm().text_color(|| tokens::muted_foreground()))
                })),
        ))
}

/// Outline panel: the symbols of the open file, static for now.
pub fn outline_panel() -> impl IntoElement {
    let symbols = vec!["Ide", "new", "run"];
    view()
        .flex_1()
        .flex_col()
        .child(panel_header("Outline", view().flex_row()))
        .child(panel_body(
            view()
                .flex_col()
                .p_2()
                .gap_1()
                .children(symbols.into_iter().map(|s| {
                    view()
                        .px_2()
                        .h_7()
                        .flex_row()
                        .items_center()
                        .rounded_md()
                        .child(text(s).text_sm().text_color(|| tokens::foreground()))
                })),
        ))
}

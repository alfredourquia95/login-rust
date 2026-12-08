//! Status bar (24dp): branch, diagnostics, LSP state, bridge tick counter
//! (spike F0), cursor position, language, encoding.

use nsh_core::prelude::*;

use crate::demo;
use crate::state::Shared;
use crate::ui::icons::{ALERT_TRIANGLE, GIT_BRANCH, X_CIRCLE, ZAP, icon};
use crate::ui::tokens;

fn item(paths: &'static str, label: String) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(icon(paths, 12.0).text_color(|| tokens::statusbar_foreground()))
        .child(text(label).text_xs().text_color(|| tokens::statusbar_foreground()))
}

pub fn status_bar(state: &Shared) -> impl IntoElement {
    let ticks = state.bridge_ticks;
    let active = state.active_file;

    view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_2()
        .h_6()
        .bg(|| tokens::statusbar())
        .child(item(GIT_BRANCH, "main".to_string()))
        .child(item(X_CIRCLE, "0".to_string()))
        .child(item(ALERT_TRIANGLE, "0".to_string()))
        .child(text("LSP: off").text_xs().text_color(|| tokens::statusbar_foreground()))
        .child(view().flex_1())
        .child(dynamic(move || item(ZAP, format!("bridge {}", ticks.get()))))
        .child(text("Ln 1, Col 1").text_xs().text_color(|| tokens::statusbar_foreground()))
        .child(dynamic(move || {
            let language = active
                .get()
                .map(|p| demo::language_for(&p))
                .unwrap_or("text");
            text(language).text_xs().text_color(|| tokens::statusbar_foreground())
        }))
        .child(text("UTF-8").text_xs().text_color(|| tokens::statusbar_foreground()))
}

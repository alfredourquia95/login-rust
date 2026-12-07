//! Status bar: the thin strip at the bottom of the IDE window with the
//! branch, the active file and the cursor position.

use nsh_core::prelude::*;

use crate::domain::workspace::Workspace;
use crate::ui::tokens;

pub fn status_bar(ws: &Workspace) -> impl IntoElement {
    let selected = ws.selected_file;
    view()
        .flex_row()
        .items_center()
        .gap_4()
        .px_3()
        .h_7()
        .border_t_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::statusbar())
        .child(text("main").text_xs().text_color(|| tokens::statusbar_foreground()))
        .child(dynamic(move || {
            let label = selected
                .get()
                .map(|id| format!("{}  -  rust", id))
                .unwrap_or_else(|| "no file open".to_string());
            text(label).text_xs().text_color(|| tokens::statusbar_foreground())
        }))
        .child(view().flex_1())
        .child(text("Ln 1, Col 1").text_xs().text_color(|| tokens::statusbar_foreground()))
        .child(text("UTF-8").text_xs().text_color(|| tokens::statusbar_foreground()))
}

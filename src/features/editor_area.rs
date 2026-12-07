//! Editor panel: the file selected in the explorer rendered in the code
//! `Editor`, with an empty state when nothing is open.

use nsh_base::editor::{EditorClasses, editor};
use nsh_core::prelude::*;

use crate::domain::workspace::Workspace;
use crate::ui::panel::panel_body;
use crate::ui::tokens;

pub fn editor_area(ws: &Workspace) -> impl IntoElement {
    let documents = ws.documents.clone();
    let selected = ws.selected_file;

    panel_body(view().flex_1().child(dynamic(move || {
        let id = selected.get();
        let doc = id.as_deref().and_then(|id| documents.get(id));
        match doc {
            Some(doc) => {
                let content = signal(SharedString::from(doc.content.clone()));
                let language = doc.language.clone();
                let doc_id = doc.id.clone();
                let mut classes = EditorClasses::default();
                classes.gutter = Some("border-r border-border".into());
                classes.line_number = Some("text-xs".into());
                classes.content = Some("font-mono text-[13px]".into());
                classes.active_line = Some("bg-accent/40".into());
                editor()
                    .value(move || Some(content.get()))
                    .on_change(move |v: &SharedString| content.set(v.clone()))
                    .language(language.clone())
                    .line_numbers(true)
                    .folding(true)
                    .active_line(true)
                    .accessibility_label(format!("Editor {}", doc_id))
                    .classes(classes)
                    .flex_1()
                    .into_element()
            }
            None => view()
                .flex_1()
                .items_center()
                .justify_center()
                .bg(|| tokens::editor_bg())
                .child(
                    text("Select a file in the explorer to edit it")
                        .text_sm()
                        .text_color(|| tokens::muted_foreground()),
                )
                .into_element(),
        }
    })))
}

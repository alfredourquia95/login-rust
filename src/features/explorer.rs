//! Explorer panel: the project tree (`Tree`) with a search field above it.

use nsh_base::{SelectValue, TreeEntry, TreeItem, input, tree};
use nsh_core::prelude::*;

use crate::domain::files::FileNode;
use crate::domain::workspace::Workspace;
use crate::ui::panel::{panel_body, panel_header};
use crate::ui::tokens;

fn to_tree_item(node: &FileNode) -> TreeItem {
    let item = TreeItem::new(node.id.clone(), node.label.clone());
    if node.is_dir {
        item.children(node.children.iter().map(to_tree_item))
    } else {
        item
    }
}

pub fn explorer(ws: &Workspace) -> impl IntoElement {
    let query = signal(String::new());
    let selected = ws.selected_file;
    let items = ws.files.clone();
    let doc_ids: Vec<String> = ws.documents.keys().cloned().collect();

    let header_actions = view().flex_row().gap_1().child(
        input()
            .value(move || query.get())
            .on_change(move |t: &str| query.set(t.to_string()))
            .placeholder("Search files")
            .text_sm()
            .h_7()
            .w(px(140.0))
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(|| tokens::border())
            .bg(|| tokens::background()),
    );

    view()
        .flex_1()
        .flex_col()
        .child(panel_header("Explorer", header_actions))
        .child(panel_body(
            tree()
                .items(items.iter().map(to_tree_item).collect::<Vec<_>>())
                .default_expanded(vec!["src".into(), "src/ui".into()])
                .selected(move || SelectValue::from(selected.get()))
                .on_selected_change(move |id: &SharedString| {
                    if doc_ids.iter().any(|d| d.as_str() == id.as_str()) {
                        selected.set(Some(id.clone()));
                    }
                })
                .accessibility_label("Project files")
                .flex_1()
                .list_class("p-1")
                .item_class(
                    "group rounded-md hover:bg-accent selected:bg-primary/10 \
                     focus-visible:outline-2 focus-visible:outline-ring disabled:opacity-50",
                )
                .render_item(|entry: &TreeEntry| {
                    view()
                        .flex_row()
                        .gap_2()
                        .h_7()
                        .items_center()
                        .pl(px(6.0 + 14.0 * entry.depth as f32))
                        .child(
                            text(entry.label.clone())
                                .text_sm()
                                .text_color(|| tokens::foreground()),
                        )
                })
                .empty(
                    view()
                        .p_4()
                        .child(text("No files match").text_sm().text_color(|| tokens::muted_foreground())),
                ),
        ))
}

//! Explorer panel: the real project `Tree`; search, Git and debug are
//! separate panels so each can move independently in the workspace.

use qrush_ui::controls::{tree, SelectValue, TreeEntry, TreeItem};
use nsh_core::prelude::*;

use qrush_bridge::demo::FileNode;
use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::chrome::section_header;
use qrush_ui::tokens;

fn to_tree_item(node: &FileNode) -> TreeItem {
    let item = TreeItem::new(node.id.clone(), node.label.clone());
    if node.is_dir {
        item.children(node.children.iter().map(to_tree_item))
    } else {
        item
    }
}

fn explorer_tree(state: &Shared) -> impl IntoElement {
    let items: Vec<TreeItem> = state.files.iter().map(to_tree_item).collect();
    let active = state.active_file;
    let st = state.clone();

    tree()
        .items(items)
        .default_expanded(vec![
            "crates".into(),
            "crates/qrush-core".into(),
            "crates/qrush-app".into(),
        ])
        .selected(move || SelectValue::from(active.get()))
        .on_selected_change(move |id: &SharedString| st.open_file(id.clone()))
        .accessibility_label("Project files")
        .flex_1()
        .list_class("p-1")
        .item_class(
            "group rounded-sm hover:bg-sidebar-accent selected:bg-sidebar-accent \
             focus-visible:outline-2 focus-visible:outline-ring disabled:opacity-50",
        )
        .render_item(|entry: &TreeEntry| {
            view()
                .flex_row()
                .gap_2()
                .h_8()
                .items_center()
                .pl(px(6.0 + 14.0 * entry.depth as f32))
                .child(
                    text(entry.label.clone())
                        .text_sm()
                        .text_color(|| tokens::foreground()),
                )
        })
        .empty(
            view().p_4().child(
                text("No files open")
                    .text_sm()
                    .text_color(|| tokens::muted_foreground()),
            ),
        )
}

pub fn side_bar(state: &Shared) -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(section_header("EXPLORER"))
        .child(explorer_tree(state))
}

pub struct ExplorerPanel;

impl Panel for ExplorerPanel {
    fn id(&self) -> &'static str {
        "explorer:main"
    }
    fn title(&self) -> &'static str {
        "Explorer"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        side_bar(state).into_element()
    }
}

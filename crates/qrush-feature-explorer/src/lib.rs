//! Sidebar: the section selected in the activity bar. The explorer is a
//! real `Tree`; search/git/debug are stubs for their phases.

use nsh_base::{SelectValue, TreeEntry, TreeItem, button, input, tree};
use nsh_core::prelude::*;

use qrush_bridge::demo::FileNode;
use qrush_bridge::panel::Panel;
use qrush_bridge::state::{Activity, Shared};
use qrush_ui::chrome::{empty_state, section_header};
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
        .default_expanded(vec!["crates".into(), "crates/qrush-core".into(), "crates/qrush-app".into()])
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
            view()
                .p_4()
                .child(text("No files open").text_sm().text_color(|| tokens::muted_foreground())),
        )
}

fn search_section(state: &Shared) -> impl IntoElement {
    let query = signal(String::new());
    view()
        .flex_1()
        .flex_col()
        .child(
            view().p_2().child(
                input()
                    .value(move || query.get())
                    .on_change(move |t: &str| query.set(t.to_string()))
                    .placeholder("Search across files")
                    .text_sm()
                    .h_8()
                    .px_2()
                    .rounded_sm()
                    .border_1()
                    .border_color(|| tokens::border())
                    .bg(|| tokens::background()),
            ),
        )
        .child(empty_state("Search results arrive with FsPort (Phase 2)"))
}

pub fn side_bar(state: &Shared) -> impl IntoElement {
    let activity = state.activity;
    let st = state.clone();

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(dynamic(move || {
            let title = match activity.get() {
                Activity::Explorer => "EXPLORER",
                Activity::Search => "SEARCH",
                Activity::Git => "SOURCE CONTROL",
                Activity::Debug => "RUN AND DEBUG",
            };
            section_header(title)
        }))
        .child(dynamic(move || match activity.get() {
            Activity::Explorer => explorer_tree(&st).into_element(),
            Activity::Search => search_section(&st).into_element(),
            Activity::Git => empty_state("Git status arrives with VcsPort (Phase 2)").into_element(),
            Activity::Debug => debug_section(&st).into_element(),
        }))
}

/// Run & Debug section: the uProot spike button and its live log. The
/// view only invokes `state.run_spike` and renders the projected log.
fn debug_section(state: &Shared) -> impl IntoElement {
    let st = state.clone();
    let spike_log = state.spike_log;

    view()
        .flex_1()
        .flex_col()
        .child(
            view().p_2().child(
                button()
                    .on_press(move || (st.run_spike)(&st))
                    .accessibility_label("Run uProot spike")
                    .h_10()
                    .px_3()
                    .rounded_md()
                    .bg(|| tokens::primary())
                    .child(
                        text("Run uProot spike")
                            .text_sm()
                            .text_color(|| tokens::primary_foreground()),
                    ),
            ),
        )
        .child(
            scroll().flex_1().child(dynamic(move || {
                let lines = spike_log.get();
                view()
                    .flex_col()
                    .p_2()
                    .gap_1()
                    .children(lines.into_iter().map(|line| {
                        text(line)
                            .text_xs()
                            .text_color(|| tokens::foreground())
                            .into_element()
                    }))
            })),
        )
}

/// The shell-facing panel: implements the `Panel` contract so the shell
/// can compose this feature by id, without knowing its concrete type.
pub struct ExplorerPanel;

impl Panel for ExplorerPanel {
    fn id(&self) -> &'static str { "sidebar" }
    fn title(&self) -> &'static str { "Explorer" }
    fn render(&self, state: &Shared) -> AnyElement {
        side_bar(state).into_element()
    }
}

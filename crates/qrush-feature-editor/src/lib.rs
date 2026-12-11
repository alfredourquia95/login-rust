//! Editor pane: document tabs, breadcrumbs, and the code `Editor` with an
//! empty state when no file is open.

use nsh_base::button;
use nsh_base::editor::{EditorClasses, editor};
use nsh_core::prelude::*;

use qrush_bridge::demo;
use qrush_bridge::panel::Panel;
use qrush_bridge::state::{EditorPane, Shared};
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::X;
use qrush_ui::tokens;

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn active_file(state: &Shared, pane: EditorPane) -> Signal<Option<SharedString>> {
    match pane {
        EditorPane::Primary => state.active_file,
        EditorPane::Secondary => state.secondary_file,
    }
}

fn tab(state: &Shared, pane: EditorPane, id: SharedString) -> impl IntoElement {
    let active = active_file(state, pane);
    let st_open = state.clone();
    let st_close = state.clone();
    let label = file_name(&id).to_string();
    let id_open = id.clone();
    let id_close = id.clone();
    let selected_bg = {
        let id = id.clone();
        move || active.get().as_ref() == Some(&id)
    };
    let selected_fg = {
        let id = id.clone();
        move || active.get().as_ref() == Some(&id)
    };

    view()
        .flex_row()
        .items_center()
        .h_9()
        .border_r_1()
        .border_color(|| tokens::border())
        .bg(move || {
            if selected_bg() {
                tokens::editor_bg()
            } else {
                tokens::sidebar()
            }
        })
        .child(
            button()
                .on_press(move || st_open.select_file_in(pane, id_open.clone()))
                .accessibility_label(format!("Open {}", label))
                .h_9()
                .px_3()
                .child(text(label).text_sm().text_color(move || {
                    if selected_fg() {
                        tokens::foreground()
                    } else {
                        tokens::muted_foreground()
                    }
                })),
        )
        .child(icon_button(
            X,
            "Close editor",
            || false,
            move || st_close.close_file(&id_close),
        ))
}

fn tab_strip(state: &Shared, pane: EditorPane) -> impl IntoElement {
    let open_files = state.open_files;
    let st = state.clone();
    view()
        .flex_row()
        .h_9()
        .border_b_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::sidebar())
        .child(dynamic(move || {
            let tabs = open_files.get();
            view()
                .flex_row()
                .children(tabs.into_iter().map(|id| tab(&st, pane, id).into_element()))
        }))
}

fn breadcrumbs(state: &Shared, pane: EditorPane) -> impl IntoElement {
    let active = active_file(state, pane);
    view()
        .flex_row()
        .items_center()
        .h_6()
        .px_3()
        .border_b_1()
        .border_color(|| tokens::border())
        .child(dynamic(move || {
            let crumbs = active
                .get()
                .map(|p| p.split('/').collect::<Vec<_>>().join("  >  "))
                .unwrap_or_default();
            text(crumbs)
                .text_xs()
                .text_color(|| tokens::muted_foreground())
        }))
}

fn open_editor(state: &Shared, id: &str) -> impl IntoElement {
    let doc = state.documents.get(id);
    let (language, initial) = match doc {
        Some(d) => (d.language.to_string(), d.content.to_string()),
        None => (demo::language_for(id).to_string(), String::new()),
    };
    let content = signal(SharedString::from(initial));
    let mut classes = EditorClasses::default();
    classes.gutter = Some("border-r border-border".into());
    classes.line_number = Some("text-xs".into());
    classes.content = Some("font-mono text-[14px]".into());
    classes.active_line = Some("bg-accent/30".into());

    editor()
        .value(move || Some(content.get()))
        .on_change(move |v: &SharedString| content.set(v.clone()))
        .language(language)
        .line_numbers(true)
        .folding(true)
        .active_line(true)
        .accessibility_label(format!("Editor {}", id))
        .classes(classes)
        .flex_1()
}

fn editor_pane_for(state: &Shared, pane: EditorPane) -> impl IntoElement {
    let active = active_file(state, pane);
    let st = state.clone();
    let panel_id = match pane {
        EditorPane::Primary => "editor:primary",
        EditorPane::Secondary => "editor:secondary",
    };
    let st_focus = state.clone();

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::editor_bg())
        .on_focus(move || st_focus.focus_panel(SharedString::from(panel_id)))
        .child(tab_strip(state, pane))
        .child(breadcrumbs(state, pane))
        .child(dynamic(move || match active.get() {
            Some(id) => open_editor(&st, &id).into_element(),
            None => view()
                .flex_1()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .child(
                    text("QRUSH WORKSPACE")
                        .text_2xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(|| tokens::foreground()),
                )
                .child(
                    text("Select a file in the explorer to start editing")
                        .text_sm()
                        .text_color(|| tokens::muted_foreground()),
                )
                .into_element(),
        }))
}

pub fn editor_pane(state: &Shared) -> impl IntoElement {
    editor_pane_for(state, EditorPane::Primary)
}

/// The shell-facing panel: implements the `Panel` contract so the shell
/// can compose this feature by id, without knowing its concrete type.
pub struct EditorPanel;

impl Panel for EditorPanel {
    fn id(&self) -> &'static str {
        "editor:primary"
    }
    fn title(&self) -> &'static str {
        "Editor"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        editor_pane_for(state, EditorPane::Primary).into_element()
    }
}

pub struct SecondaryEditorPanel;

impl Panel for SecondaryEditorPanel {
    fn id(&self) -> &'static str {
        "editor:secondary"
    }
    fn title(&self) -> &'static str {
        "Editor 2"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        editor_pane_for(state, EditorPane::Secondary).into_element()
    }
}

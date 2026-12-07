//! The IDE shell: toolbar on top, the rearrangeable `DockArea` in the
//! middle, status bar at the bottom. On Android the dock switches to its
//! compact presentation (drawers + bottom sheet) under 600pt wide and to
//! the full workspace above it.

use nsh_base::{
    dock::{DockAreaLayout, DockPanel, DockPanelOptions, DockTab},
    dock_area, toolbar, toolbar_group, toolbar_separator,
};
use nsh_core::prelude::*;

use crate::domain::workspace::{
    PANEL_EDITOR, PANEL_EXPLORER, PANEL_OUTLINE, PANEL_PROBLEMS, PANEL_TERMINAL, Workspace,
};
use crate::features::{
    editor_area::editor_area, explorer::explorer, status_bar::status_bar,
    terminal_panel::{outline_panel, problems_panel, terminal_panel},
};
use crate::ui::{button::{ButtonVariant, ui_button}, panel::root_surface, tokens};

const PANEL_TITLES: &[(&str, &str)] = &[
    (PANEL_EXPLORER, "Explorer"),
    (PANEL_EDITOR, "Editor"),
    (PANEL_OUTLINE, "Outline"),
    (PANEL_PROBLEMS, "Problems"),
    (PANEL_TERMINAL, "Terminal"),
];

fn panel_title(id: &str) -> &'static str {
    PANEL_TITLES
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, t)| *t)
        .unwrap_or("Panel")
}

fn toolbar_button(label: &'static str, on_press: impl Fn() + 'static) -> impl IntoElement {
    ui_button(label, ButtonVariant::Ghost, on_press)
}

pub fn ide_shell() -> impl IntoElement {
    let ws = Workspace::new();
    let layout = ws.layout;
    let ws = std::rc::Rc::new(ws);
    let status_ws = ws.clone();

    root_surface(
        view()
            .flex_1()
            .flex_col()
            .child(
                toolbar()
                    .accessibility_label("IDE commands")
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .h_11()
                    .border_b_1()
                    .border_color(|| tokens::border())
                    .bg(|| tokens::sidebar())
                    .child(toolbar_group().accessibility_label("File").child(toolbar_button("New File", || {})))
                    .child(
                        toolbar_group()
                            .accessibility_label("Run")
                            .child(toolbar_button("Run", || {}))
                            .child(toolbar_button("Debug", || {})),
                    )
                    .child(toolbar_separator().w(px(1.0)).h_5().bg(|| tokens::border()))
                    .child(
                        toolbar_group()
                            .accessibility_label("View")
                            .child(toolbar_button("Explorer", || {}))
                            .child(toolbar_button("Terminal", || {})),
                    )
                    .child(view().flex_1())
                    .child(toolbar_button("Search", || {})),
            )
            .child(
                dock_area()
                    .layout(move || layout.get())
                    .on_layout_change(move |next: &DockAreaLayout| layout.set(next.clone()))
                    .panels(vec![
                        DockPanelOptions::new(PANEL_EXPLORER),
                        DockPanelOptions::new(PANEL_EDITOR),
                        DockPanelOptions::new(PANEL_OUTLINE),
                        DockPanelOptions::new(PANEL_PROBLEMS),
                        DockPanelOptions::new(PANEL_TERMINAL),
                    ])
                    .flex_1()
                    .group_style(|s| s.bg(|| tokens::background()))
                    .tab_bar_style(|s| {
                        s.flex_row()
                            .h_9()
                            .border_b_1()
                            .border_color(|| tokens::border())
                            .bg(|| tokens::sidebar())
                    })
                    .tab_style(|s| {
                        s.px_3()
                            .h_9()
                            .text_sm()
                            .border_b(px(2.0))
                            .border_color(|| tokens::background())
                            .selected(|s| s.bg(|| tokens::background()).border_color(|| tokens::primary()))
                    })
                    .handle_style(|s| s.bg(|| tokens::border()))
                    .dock_style(|s| s.bg(|| tokens::sidebar()).border_color(|| tokens::border()))
                    .render_tab(|tab: &DockTab| {
                        let active = tab.active;
                        text(panel_title(&tab.panel.to_string()))
                            .text_sm()
                            .text_color(move || {
                                if active { tokens::foreground() } else { tokens::muted_foreground() }
                            })
                    })
                    .render_panel(move |panel: &DockPanel| {
                        let ws = ws.clone();
                        let id = panel.id.to_string();
                        match id.as_str() {
                            PANEL_EXPLORER => explorer(&ws).into_element(),
                            PANEL_EDITOR => editor_area(&ws).into_element(),
                            PANEL_PROBLEMS => problems_panel().into_element(),
                            PANEL_OUTLINE => outline_panel().into_element(),
                            PANEL_TERMINAL => terminal_panel().into_element(),
                            _ => view()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .child(text(panel_title(&id)).text_color(|| tokens::muted_foreground()))
                                .into_element(),
                        }
                    }),
            )
            .child(status_bar(&status_ws)),
    )
}

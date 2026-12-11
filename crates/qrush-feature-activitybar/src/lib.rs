//! Activity bar: the 48dp icon strip on the far left. Opens workspace
//! panels by stable id and keeps the terminal and palette commands close.

use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::{Activity, Shared, TouchMode, WorkspaceCommand};
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::{
    APPEARANCE, COMMAND, FILES, GIT_BRANCH, PLAY, SEARCH, SETTINGS, TERMINAL, UBUNTU, ZAP,
};
use qrush_ui::tokens;

fn open_section(state: &Shared, section: Activity, panel: &'static str) {
    state.activity.set(section);
    state.open_panel(SharedString::from(panel));
}

pub fn activity_bar(state: &Shared) -> impl IntoElement {
    let activity = state.activity;
    let terminal_visible = state.terminal_visible;
    let palette_open = state.palette_open;
    let focused_panel = state.focused_panel;
    let touch_mode = state.touch_mode;
    let st_explorer = state.clone();
    let st_search = state.clone();
    let st_git = state.clone();
    let st_debug = state.clone();
    let st_terminal = state.clone();
    let st_assistant = state.clone();
    let st_ubuntu = state.clone();
    let st_appearance = state.clone();
    let st_settings = state.clone();

    view()
        .w(move || {
            if touch_mode.get() == TouchMode::Touch {
                px(56.0)
            } else {
                px(48.0)
            }
        })
        .flex_col()
        .items_center()
        .py_2()
        .gap_1()
        .border_r_1()
        .border_color(|| tokens::sidebar_border())
        .bg(|| tokens::sidebar())
        .child(icon_button(
            FILES,
            "Explorer",
            move || activity.get() == Activity::Explorer,
            move || open_section(&st_explorer, Activity::Explorer, "explorer:main"),
        ))
        .child(icon_button(
            SEARCH,
            "Search",
            move || activity.get() == Activity::Search,
            move || open_section(&st_search, Activity::Search, "search:main"),
        ))
        .child(icon_button(
            GIT_BRANCH,
            "Source control",
            move || activity.get() == Activity::Git,
            move || open_section(&st_git, Activity::Git, "git:main"),
        ))
        .child(icon_button(
            PLAY,
            "Run and debug",
            move || activity.get() == Activity::Debug,
            move || open_section(&st_debug, Activity::Debug, "debug:main"),
        ))
        .child(view().flex_1())
        .child(icon_button(
            ZAP,
            "QRUSH IA",
            move || {
                focused_panel
                    .get()
                    .is_some_and(|id| id.as_str() == "assistant:main")
            },
            move || st_assistant.open_panel(SharedString::from("assistant:main")),
        ))
        .child(icon_button(
            UBUNTU,
            "Ubuntu Files",
            move || {
                focused_panel
                    .get()
                    .is_some_and(|id| id.as_str() == "ubuntu:main")
            },
            move || st_ubuntu.open_panel(SharedString::from("ubuntu:main")),
        ))
        .child(icon_button(
            APPEARANCE,
            "Apariencia",
            move || {
                focused_panel
                    .get()
                    .is_some_and(|id| id.as_str() == "appearance:main")
            },
            move || st_appearance.open_panel(SharedString::from("appearance:main")),
        ))
        .child(icon_button(
            SETTINGS,
            "Ajustes",
            move || {
                focused_panel
                    .get()
                    .is_some_and(|id| id.as_str() == "settings:main")
            },
            move || st_settings.open_panel(SharedString::from("settings:main")),
        ))
        .child(icon_button(
            TERMINAL,
            "Toggle terminal",
            move || terminal_visible.get(),
            move || {
                if st_terminal.terminal_visible.get() {
                    st_terminal.workspace_command(WorkspaceCommand::ClosePanel(
                        SharedString::from("terminal:main"),
                    ));
                } else {
                    st_terminal.open_panel(SharedString::from("terminal:main"));
                }
            },
        ))
        .child(icon_button(
            COMMAND,
            "Command palette",
            move || palette_open.get(),
            move || palette_open.set(true),
        ))
}

/// The shell-facing panel: implements the `Panel` contract so the shell
/// can compose this feature by id, without knowing its concrete type.
pub struct ActivityBarPanel;

impl Panel for ActivityBarPanel {
    fn id(&self) -> &'static str {
        "activitybar"
    }
    fn title(&self) -> &'static str {
        "Activity Bar"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        activity_bar(state).into_element()
    }
}

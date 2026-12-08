//! Activity bar: the 48dp icon strip on the far left. Selects which
//! section the sidebar shows; terminal and palette toggles at the bottom.

use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::{Activity, Shared};
use qrush_ui::chrome::icon_button;
use qrush_ui::icons::{COMMAND, FILES, GIT_BRANCH, PLAY, SEARCH, TERMINAL};
use qrush_ui::tokens;

pub fn activity_bar(state: &Shared) -> impl IntoElement {
    let activity = state.activity;
    let terminal_visible = state.terminal_visible;
    let palette_open = state.palette_open;

    view()
        .w(px(48.0))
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
            move || activity.set(Activity::Explorer),
        ))
        .child(icon_button(
            SEARCH,
            "Search",
            move || activity.get() == Activity::Search,
            move || activity.set(Activity::Search),
        ))
        .child(icon_button(
            GIT_BRANCH,
            "Source control",
            move || activity.get() == Activity::Git,
            move || activity.set(Activity::Git),
        ))
        .child(icon_button(
            PLAY,
            "Run and debug",
            move || activity.get() == Activity::Debug,
            move || activity.set(Activity::Debug),
        ))
        .child(view().flex_1())
        .child(icon_button(
            TERMINAL,
            "Toggle terminal",
            move || terminal_visible.get(),
            move || terminal_visible.set(!terminal_visible.get()),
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
    fn id(&self) -> &'static str { "activitybar" }
    fn title(&self) -> &'static str { "Activity Bar" }
    fn render(&self, state: &Shared) -> AnyElement {
        activity_bar(state).into_element()
    }
}

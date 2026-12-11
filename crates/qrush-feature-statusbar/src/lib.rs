//! Status bar (24dp): branch, diagnostics, LSP state, bridge tick counter
//! (spike F0), cursor position, language, encoding.

use nsh_core::prelude::*;

use qrush_bridge::demo;
use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::icons::{ALERT_TRIANGLE, GIT_BRANCH, X_CIRCLE, ZAP, icon};
use qrush_ui::tokens;

fn item(paths: &'static str, label: String) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(icon(paths, 12.0).text_color(|| tokens::statusbar_foreground()))
        .child(
            text(label)
                .text_xs()
                .text_color(|| tokens::statusbar_foreground()),
        )
}

pub fn status_bar(state: &Shared) -> impl IntoElement {
    let ticks = state.bridge_ticks;
    let active = state.active_file;
    let focused = state.focused_panel;

    view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_2()
        .h_6()
        .overflow_hidden()
        .bg(|| tokens::statusbar())
        .child(item(GIT_BRANCH, "main".to_string()))
        .child(item(X_CIRCLE, "0".to_string()))
        .child(item(ALERT_TRIANGLE, "0".to_string()))
        .child(
            text("LSP: off")
                .text_xs()
                .text_color(|| tokens::statusbar_foreground()),
        )
        .child(view().flex_1())
        .child(dynamic(move || {
            item(ZAP, format!("bridge {}", ticks.get()))
        }))
        .child(dynamic(move || {
            let panel = focused
                .get()
                .map(|id| id.to_string())
                .unwrap_or_else(|| "none".to_string());
            text(format!("Panel: {panel}"))
                .text_xs()
                .text_color(|| tokens::statusbar_foreground())
        }))
        .child(dynamic(|| {
            (window().width >= px(700.0)).then(|| {
                text("mod+J Terminal · mod+1/2/3 Presets")
                    .text_xs()
                    .text_color(|| tokens::statusbar_foreground())
            })
        }))
        .child(dynamic(move || {
            let language = active
                .get()
                .map(|p| demo::language_for(&p))
                .unwrap_or("text");
            text(language)
                .text_xs()
                .text_color(|| tokens::statusbar_foreground())
        }))
}

/// The shell-facing panel: implements the `Panel` contract so the shell
/// can compose this feature by id, without knowing its concrete type.
pub struct StatusBarPanel;

impl Panel for StatusBarPanel {
    fn id(&self) -> &'static str {
        "statusbar"
    }
    fn title(&self) -> &'static str {
        "Status Bar"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        status_bar(state).into_element()
    }
}

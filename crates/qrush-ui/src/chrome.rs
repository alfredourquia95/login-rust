//! Shared chrome: sidebar section headers, icon buttons, empty states.

use nsh_base::button;
use nsh_core::prelude::*;

use super::icons::icon;
use super::tokens;

/// Sidebar section header ("EXPLORER", "SEARCH", ...): VS Code style,
/// uppercase, small, muted.
pub fn section_header(title: &'static str) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .px_3()
        .h_9()
        .child(
            text(title)
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

/// A 48dp touch-target icon button (Android minimum), selected state
/// shown with the accent color.
pub fn icon_button(
    paths: &'static str,
    label: &'static str,
    selected: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_press)
        .accessibility_label(label)
        .size_12()
        .items_center()
        .justify_center()
        .child(
            icon(paths, 22.0).text_color(move || {
                if selected() { tokens::foreground() } else { tokens::muted_foreground() }
            }),
        )
}

/// Centered muted message, for panels that are stubs in this phase.
pub fn empty_state(message: &'static str) -> impl IntoElement {
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .p_6()
        .child(
            text(message)
                .text_sm()
                .text_color(|| tokens::muted_foreground()),
        )
}

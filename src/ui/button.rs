//! The app's `Button`: a styled `nsh_base::button` with the variants the
//! IDE uses (primary, ghost, icon). Features take variants, not colors.

use nsh_base::button;
use nsh_core::prelude::*;

use super::tokens;

pub enum ButtonVariant {
    Primary,
    Ghost,
    Icon,
}

pub fn ui_button(
    label: &'static str,
    variant: ButtonVariant,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let base = button()
        .on_press(on_press)
        .accessibility_label(label)
        .rounded_md()
        .items_center()
        .justify_center();
    match variant {
        ButtonVariant::Primary => base
            .px_4()
            .h_9()
            .bg(|| tokens::primary())
            .hover(|s| s.bg(|| tokens::primary()))
            .active(|s| s.bg(|| tokens::primary()))
            .child(text(label).text_sm().text_color(|| tokens::primary_foreground())),
        ButtonVariant::Ghost => base
            .px_3()
            .h_8()
            .hover(|s| s.bg(|| tokens::accent()))
            .active(|s| s.bg(|| tokens::accent()))
            .child(text(label).text_sm().text_color(|| tokens::foreground())),
        ButtonVariant::Icon => base
            .size_8()
            .rounded_md()
            .hover(|s| s.bg(|| tokens::accent()))
            .active(|s| s.bg(|| tokens::accent()))
            .child(text(label).text_sm().text_color(|| tokens::muted_foreground())),
    }
}

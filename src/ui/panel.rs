//! Styled panel chrome: a section header over content, the IDE's panels'
//! shared look.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens;

/// A panel title row ("EXPLORER", "TERMINAL", ...): uppercase, small,
/// muted, with the panel's actions on the right.
pub fn panel_header(title: &'static str, actions: impl IntoElement) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .h_9()
        .border_b_1()
        .border_color(|| tokens::border())
        .child(
            text(title.to_uppercase())
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| tokens::muted_foreground()),
        )
        .child(actions)
}

/// A panel body: fills what is left of the panel.
pub fn panel_body(content: impl IntoElement) -> impl IntoElement {
    view()
        .flex_1()
        .bg(|| tokens::sidebar())
        .overflow_hidden()
        .child(content)
}

/// The root surface of the whole IDE window.
pub fn root_surface(content: impl IntoElement) -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::background())
        .text_color(|| tokens::foreground())
        .child(content)
}

/// The theme's corner radius token.
#[allow(dead_code)]
pub fn radius() -> Points {
    theme().radius
}

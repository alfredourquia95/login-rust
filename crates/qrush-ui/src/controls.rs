//! Wrappers around `nsh/base` controls. Every feature should import from
//! here instead of `nsh/base` directly. Controls take variants, sizes and
//! states — never colors or radii. A look `ui` lacks becomes a new variant
//! here first.
//
// The builders are re-exported so features can keep chaining modifiers
//! (`.disabled()`, `.selected()`, `.hover()`, …) while importing from the
//! app's `ui` layer rather than from `nsh/base`.

pub use nsh_base::{button, editor, input, tree, EditorClasses, SelectValue, TerminalEvent, TreeEntry, TreeItem, terminal};
use nsh_core::prelude::*;

use super::tokens;

/// Button variant. Controls style through the shared design system, never
/// raw colors.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

/// Button size. Maps to the platform's minimum touch target on mobile.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Small,   // 40dp
    Default, // 48dp (Android minimum)
    Large,   // 56dp (touch mode)
}

impl ButtonSize {
    pub fn dp(self) -> f32 {
        match self {
            ButtonSize::Small => 40.0,
            ButtonSize::Default => tokens::TOUCH_TARGET,
            ButtonSize::Large => 56.0,
        }
    }
}

/// Primary action button: filled, accent background, hover/press/focus
/// states, 48dp touch target by default.
pub fn action_button(
    label: &'static str,
    on_press: impl Fn() + 'static,
    variant: ButtonVariant,
    size: ButtonSize,
    selected: impl Fn() -> bool + 'static,
) -> impl IntoElement {
    let st = selected;
    let base = button()
        .on_press(on_press)
        .accessibility_label(label)
        .test_id(label)
        .h(px(size.dp()))
        .px_3()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()).opacity(0.78))
        .selected_style(|style| style.bg(|| tokens::accent()).border_color(|| tokens::primary()))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .child(
            text(label)
                .text_sm()
                .text_color(move || {
                    if st() {
                        tokens::foreground()
                    } else {
                        tokens::muted_foreground()
                    }
                }),
        );

    match variant {
        ButtonVariant::Primary => base.bg(|| tokens::accent()),
        ButtonVariant::Secondary => base.bg(|| tokens::sidebar()),
        ButtonVariant::Ghost => base.bg(|| tokens::background()),
        ButtonVariant::Destructive => base.bg(|| tokens::warning()),
    }
    .into_element()
}

/// Destructive action button: filled with the destructive color.
pub fn destructive_button(
    label: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    action_button(label, on_press, ButtonVariant::Destructive, ButtonSize::Default, || false)
}

/// Text input: bordered, focus ring, disabled state.
pub fn text_input(
    label: &'static str,
    placeholder: &'static str,
    value: impl Fn() -> String + 'static,
    on_change: impl Fn(&str) + 'static,
    disabled: impl Fn() -> bool + 'static,
) -> impl IntoElement {
    input()
        .value(value)
        .on_change(on_change)
        .placeholder(placeholder.to_string())
        .label(label)
        .min_h_12()
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(move || {
            if disabled() {
                tokens::muted_foreground()
            } else {
                tokens::border()
            }
        })
        .bg(|| tokens::background())
        .text_color(|| tokens::foreground())
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .disabled_style(|style| style.opacity(0.4))
        .into_element()
}

/// File tree: selectable tree of items with empty state.
pub fn file_tree(
    items: Vec<TreeItem>,
    default_expanded: Vec<SharedString>,
    selected: impl Fn() -> SelectValue + 'static,
    on_selected_change: impl Fn(&SharedString) + 'static,
    empty: impl IntoElement + 'static,
) -> impl IntoElement {
    tree()
        .items(items)
        .default_expanded(default_expanded)
        .selected(selected)
        .on_selected_change(on_selected_change)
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
        .empty(empty)
        .into_element()
}

/// Code editor: gutter, line numbers, folding, active line, monospace.
pub fn code_editor(
    value: impl Fn() -> Option<SharedString> + 'static,
    on_change: impl Fn(&SharedString) + 'static,
    language: &'static str,
) -> impl IntoElement {
    let mut classes = EditorClasses::default();
    classes.gutter = Some("border-r border-border".into());
    classes.line_number = Some("text-xs".into());
    classes.content = Some("font-mono text-[14px]".into());
    classes.active_line = Some("bg-accent/30".into());

    editor()
        .value(value)
        .on_change(on_change)
        .language(language)
        .line_numbers(true)
        .folding(true)
        .active_line(true)
        .accessibility_label("Code editor")
        .classes(classes)
        .flex_1()
        .into_element()
}

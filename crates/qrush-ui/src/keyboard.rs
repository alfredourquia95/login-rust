//! Extended touch keyboard for terminal editors.
//!
//! Motion inventory: hover, press, focus and sticky selection use immediate
//! native state styles so terminal input feedback is never delayed. There are
//! no entering/leaving surfaces, glyph swaps, gestures or layout transitions;
//! reduced-motion therefore needs no alternate behavior.

use std::rc::Rc;

use crate::controls::button;
use nsh_core::prelude::*;

use crate::icons::icon;
use crate::tokens;

const ARROW_UP: &str = "<path d=\"M12 19V5\"/><path d=\"m5 12 7-7 7 7\"/>";
const ARROW_DOWN: &str = "<path d=\"M12 5v14\"/><path d=\"m19 12-7 7-7-7\"/>";
const ARROW_RIGHT: &str = "<path d=\"M5 12h14\"/><path d=\"m12 5 7 7-7 7\"/>";
const ARROW_LEFT: &str = "<path d=\"M19 12H5\"/><path d=\"m12 19-7-7 7-7\"/>";

type InputCallback = Rc<dyn Fn(&str)>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StickyModifier {
    Ctrl,
    Alt,
}

/// Applies an armed Ctrl/Alt from the bar to a key coming from the *system*
/// keyboard (typed into the terminal's hidden input). A single printable
/// character consumes the modifier; anything else passes through untouched,
/// leaving the modifier armed for the next real key.
pub fn apply_sticky_modifier(input: &str, sticky: Signal<Option<StickyModifier>>) -> String {
    let Some(modifier) = sticky.get_untracked() else {
        return input.to_string();
    };
    match sticky_transform(input, modifier) {
        Some(sequence) => {
            sticky.set(None);
            sequence
        }
        None => input.to_string(),
    }
}

/// `Some(sequence)` when `input` is a single keypress that consumes
/// `modifier`; `None` when it should pass through with the modifier kept.
fn sticky_transform(input: &str, modifier: StickyModifier) -> Option<String> {
    let mut chars = input.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(modified_letter(ch, Some(modifier)))
}

/// Renders the extended keyboard used above the software keyboard.
///
/// Esc, Tab and the arrow keys emit their terminal byte sequences immediately.
/// Ctrl and Alt are mutually exclusive sticky modifiers: tapping one selects
/// it, tapping it again cancels it, and tapping the other switches modifiers.
/// The next auxiliary letter consumes the active modifier. Ctrl maps ASCII
/// letters case-insensitively to their control bytes (for example Ctrl+C is
/// `"\x03"`); Alt prefixes the letter with ESC (Alt+x is `"\x1bx"`). Without
/// a modifier, the auxiliary `c`, `d`, `z`, `l`, `r` and `x` keys emit the
/// letter itself. Non-letter keys do not consume a sticky modifier.
///
/// `sticky` is shared with the system keyboard: keys typed through the
/// terminal's hidden input also consume an armed modifier (see
/// [`apply_sticky_modifier`]).
pub fn extended_keyboard_bar(
    sticky: Signal<Option<StickyModifier>>,
    on_input: impl Fn(&str) + 'static,
) -> impl IntoElement {
    let on_input: InputCallback = Rc::new(on_input);

    view()
        .w_full()
        .flex_col()
        .gap_2()
        .p_2()
        .border_t_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::sidebar())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(literal_key("Esc", "Escape", "\x1b", on_input.clone()))
                .child(literal_key("Tab", "Tab", "\t", on_input.clone()))
                .child(text_key(
                    "Ctrl",
                    "Control sticky modifier",
                    move || sticky.get() == Some(StickyModifier::Ctrl),
                    move || toggle_sticky(sticky, StickyModifier::Ctrl),
                ))
                .child(text_key(
                    "Alt",
                    "Alt sticky modifier",
                    move || sticky.get() == Some(StickyModifier::Alt),
                    move || toggle_sticky(sticky, StickyModifier::Alt),
                ))
                .child(arrow_key(
                    ARROW_LEFT,
                    "Left arrow",
                    "\x1b[D",
                    on_input.clone(),
                ))
                .child(arrow_key(ARROW_UP, "Up arrow", "\x1b[A", on_input.clone()))
                .child(arrow_key(
                    ARROW_DOWN,
                    "Down arrow",
                    "\x1b[B",
                    on_input.clone(),
                ))
                .child(arrow_key(
                    ARROW_RIGHT,
                    "Right arrow",
                    "\x1b[C",
                    on_input.clone(),
                )),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(letter_key("c", sticky, on_input.clone()))
                .child(letter_key("d", sticky, on_input.clone()))
                .child(letter_key("z", sticky, on_input.clone()))
                .child(letter_key("l", sticky, on_input.clone()))
                .child(letter_key("r", sticky, on_input.clone()))
                .child(letter_key("x", sticky, on_input)),
        )
}

fn toggle_sticky(sticky: Signal<Option<StickyModifier>>, modifier: StickyModifier) {
    sticky.update(|current| {
        *current = if *current == Some(modifier) {
            None
        } else {
            Some(modifier)
        };
    });
}

fn modified_letter(letter: char, modifier: Option<StickyModifier>) -> String {
    match modifier {
        Some(StickyModifier::Ctrl) if letter.is_ascii_alphabetic() => {
            let uppercase = letter.to_ascii_uppercase() as u8;
            char::from(uppercase - b'A' + 1).to_string()
        }
        Some(StickyModifier::Alt) => format!("\x1b{letter}"),
        _ => letter.to_string(),
    }
}

fn letter_key(
    label: &'static str,
    sticky: Signal<Option<StickyModifier>>,
    on_input: InputCallback,
) -> impl IntoElement {
    let letter = label.as_bytes()[0] as char;
    text_key(
        label,
        label,
        || false,
        move || {
            let modifier = sticky.get_untracked();
            let sequence = modified_letter(letter, modifier);
            if modifier.is_some() {
                sticky.set(None);
            }
            on_input(&sequence);
        },
    )
}

fn literal_key(
    label: &'static str,
    accessibility_label: &'static str,
    sequence: &'static str,
    on_input: InputCallback,
) -> impl IntoElement {
    text_key(
        label,
        accessibility_label,
        || false,
        move || {
            on_input(sequence);
        },
    )
}

fn text_key(
    label: &'static str,
    accessibility_label: &'static str,
    selected: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_press)
        .accessibility_label(accessibility_label)
        .selected(selected)
        .size_12()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::sidebar())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()))
        .selected_style(|style| {
            style
                .border_color(|| tokens::primary())
                .bg(|| tokens::accent())
        })
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .child(text(label).text_sm().text_color(move || {
            if selected() {
                tokens::foreground()
            } else {
                tokens::muted_foreground()
            }
        }))
}

fn arrow_key(
    paths: &'static str,
    accessibility_label: &'static str,
    sequence: &'static str,
    on_input: InputCallback,
) -> impl IntoElement {
    button()
        .on_press(move || on_input(sequence))
        .accessibility_label(accessibility_label)
        .size_12()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::sidebar())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .child(icon(paths, 20.0).text_color(|| tokens::foreground()))
}

#[cfg(test)]
mod tests {
    use super::{StickyModifier, modified_letter, sticky_transform};

    #[test]
    fn ctrl_letters_emit_control_bytes() {
        let cases = [
            ('c', "\x03"),
            ('d', "\x04"),
            ('z', "\x1a"),
            ('l', "\x0c"),
            ('r', "\x12"),
            ('x', "\x18"),
        ];

        for (letter, expected) in cases {
            assert_eq!(
                modified_letter(letter, Some(StickyModifier::Ctrl)),
                expected
            );
        }
        assert_eq!(modified_letter('C', Some(StickyModifier::Ctrl)), "\x03");
    }

    #[test]
    fn alt_and_unmodified_letters_emit_expected_sequences() {
        assert_eq!(modified_letter('x', Some(StickyModifier::Alt)), "\x1bx");
        assert_eq!(modified_letter('c', None), "c");
    }

    #[test]
    fn sticky_transform_applies_ctrl_to_single_keys() {
        assert_eq!(
            sticky_transform("c", StickyModifier::Ctrl).as_deref(),
            Some("\x03")
        );
        assert_eq!(
            sticky_transform("C", StickyModifier::Ctrl).as_deref(),
            Some("\x03")
        );
        assert_eq!(
            sticky_transform("x", StickyModifier::Alt).as_deref(),
            Some("\x1bx")
        );
    }

    #[test]
    fn sticky_transform_passes_multi_char_input_through() {
        assert_eq!(sticky_transform("ab", StickyModifier::Ctrl), None);
        assert_eq!(sticky_transform("", StickyModifier::Ctrl), None);
        assert_eq!(sticky_transform("ñ", StickyModifier::Ctrl).as_deref(), Some("ñ"));
    }
}

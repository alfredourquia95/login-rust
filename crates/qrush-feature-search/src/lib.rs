//! Search sidebar: a bounded, local AST/symbol filter over clearly labelled
//! sample data. It performs no indexing, filesystem access or analyzer calls.
//!
//! Motion inventory: hover, pressed, selected, focus and disabled use native
//! state styles; filtering replaces a small bounded result set without motion;
//! reduced-motion behavior is identical. There are no overlays, gestures,
//! loading indicators, layout transitions or live animations.

use qrush_ui::controls::{button, input};
use nsh_core::{prelude::signal as use_signal, prelude::*};

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::icons::{SEARCH, icon};
use qrush_ui::tokens;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SymbolKind {
    All,
    Function,
    Type,
}

struct SymbolSpec {
    name: &'static str,
    path: &'static str,
    line: u32,
    kind: SymbolKind,
}

const SYMBOLS: &[SymbolSpec] = &[
    SymbolSpec {
        name: "fn map_path",
        path: "crates/qrush-core/src/lib.rs",
        line: 12,
        kind: SymbolKind::Function,
    },
    SymbolSpec {
        name: "struct SessionId",
        path: "crates/qrush-core/src/lib.rs",
        line: 18,
        kind: SymbolKind::Type,
    },
    SymbolSpec {
        name: "fn main",
        path: "crates/qrush-app/src/main.rs",
        line: 4,
        kind: SymbolKind::Function,
    },
    SymbolSpec {
        name: "trait Panel",
        path: "crates/qrush-core/src/lib.rs",
        line: 24,
        kind: SymbolKind::Type,
    },
];

fn sample_badge() -> impl IntoElement {
    view()
        .px_2()
        .py_1()
        .rounded_sm()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::accent())
        .child(
            text("Datos de ejemplo")
                .text_xs()
                .text_color(|| tokens::foreground()),
        )
}

fn header() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .px_3()
        .min_h_12()
        .border_b_1()
        .border_color(|| tokens::sidebar_border())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(icon(SEARCH, 18.0).text_color(|| tokens::primary()))
                .child(
                    text("SEARCH")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
        .child(sample_badge())
}

fn filter_button(
    label: &'static str,
    kind: SymbolKind,
    current: Signal<SymbolKind>,
) -> impl IntoElement {
    let selected = move || current.get() == kind;

    button()
        .on_press(move || current.set(kind))
        .selected(selected)
        .accessibility_label(format!("Filtrar: {label}"))
        .flex_1()
        .min_h_12()
        .items_center()
        .justify_center()
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::background())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()).opacity(0.75))
        .selected_style(|style| {
            style
                .bg(|| tokens::accent())
                .border_color(|| tokens::primary())
        })
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .disabled_style(|style| style.opacity(0.4))
        .child(text(label).text_sm().text_color(move || {
            if selected() {
                tokens::foreground()
            } else {
                tokens::muted_foreground()
            }
        }))
}

fn symbol_row(symbol: &'static SymbolSpec, state: &Shared) -> impl IntoElement {
    let st = state.clone();
    let accessibility_label = format!("Abrir {} en {}", symbol.name, symbol.path);

    button()
        .on_press(move || st.open_file(SharedString::from(symbol.path)))
        .accessibility_label(accessibility_label)
        .w_full()
        .min_h_12()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::background())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()).opacity(0.75))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .disabled_style(|style| style.opacity(0.4))
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap_1()
                .child(
                    text(symbol.name)
                        .text_sm()
                        .text_color(|| tokens::foreground()),
                )
                .child(
                    text(symbol.path)
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
        .child(
            text(format!(":{}", symbol.line))
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

fn empty_results(query: Signal<String>, kind: Signal<SymbolKind>) -> impl IntoElement {
    view()
        .items_center()
        .gap_3()
        .p_4()
        .child(
            text("Sin símbolos para este filtro")
                .text_sm()
                .text_color(|| tokens::foreground()),
        )
        .child(
            text("Prueba otra consulta o muestra todos los tipos.")
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
        .child(
            button()
                .on_press(move || {
                    query.set(String::new());
                    kind.set(SymbolKind::All);
                })
                .accessibility_label("Limpiar filtro de símbolos")
                .min_h_12()
                .px_4()
                .items_center()
                .justify_center()
                .rounded_md()
                .border_1()
                .border_color(|| tokens::border())
                .bg(|| tokens::background())
                .hover(|style| style.bg(|| tokens::accent()))
                .active(|style| style.bg(|| tokens::accent()).opacity(0.75))
                .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
                .disabled_style(|style| style.opacity(0.4))
                .child(
                    text("Limpiar filtro")
                        .text_sm()
                        .text_color(|| tokens::foreground()),
                ),
        )
}

fn matches(symbol: &SymbolSpec, query: &str, kind: SymbolKind) -> bool {
    let query = query.trim().to_lowercase();
    (kind == SymbolKind::All || symbol.kind == kind)
        && (query.is_empty()
            || symbol.name.to_lowercase().contains(&query)
            || symbol.path.to_lowercase().contains(&query))
}

pub fn search_panel(state: &Shared) -> impl IntoElement {
    // NSH 0.8.1 calls the local signal constructor `signal`; the alias keeps
    // this feature's local-state ownership explicit as `use_signal`.
    let query = use_signal(String::new());
    let kind = use_signal(SymbolKind::All);
    let st = state.clone();

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(header())
        .child(
            view()
                .flex_col()
                .gap_2()
                .p_2()
                .border_b_1()
                .border_color(|| tokens::sidebar_border())
                .child(
                    input()
                        .value(move || query.get())
                        .on_change(move |value: &str| query.set(value.to_string()))
                        .placeholder("Buscar símbolo o trait…")
                        .label("Buscar símbolos AST en datos de ejemplo")
                        .text_base()
                        .min_h_12()
                        .px_3()
                        .rounded_md()
                        .border_1()
                        .border_color(|| tokens::border())
                        .bg(|| tokens::background())
                        .text_color(|| tokens::foreground())
                        .hover(|style| style.border_color(|| tokens::primary()))
                        .focus(|style| style.border_color(|| tokens::primary()))
                        .focus_visible(|style| {
                            style.outline(px(2.0)).outline_color(|| tokens::primary())
                        })
                        .disabled_style(|style| style.opacity(0.4)),
                )
                .child(
                    view()
                        .flex_row()
                        .gap_2()
                        .child(filter_button("Todos", SymbolKind::All, kind))
                        .child(filter_button("Funciones", SymbolKind::Function, kind))
                        .child(filter_button("Tipos", SymbolKind::Type, kind)),
                ),
        )
        .child(scroll().flex_1().child(dynamic(move || {
            let query_text = query.get();
            let selected_kind = kind.get();
            let filtered: Vec<&'static SymbolSpec> = SYMBOLS
                .iter()
                .filter(|symbol| matches(symbol, &query_text, selected_kind))
                .collect();

            if filtered.is_empty() {
                return empty_results(query, kind).into_element();
            }

            view()
                .flex_col()
                .gap_2()
                .p_2()
                .child(
                    text(format!(
                        "{} de {} símbolos · filtro local",
                        filtered.len(),
                        SYMBOLS.len()
                    ))
                    .text_xs()
                    .text_color(|| tokens::muted_foreground()),
                )
                .children(
                    filtered
                        .into_iter()
                        .map(|symbol| symbol_row(symbol, &st).into_element()),
                )
                .into_element()
        })))
        .child(
            view()
                .p_3()
                .border_t_1()
                .border_color(|| tokens::sidebar_border())
                .child(
                    text("QRUSH · índice AST de muestra, sin rust-analyzer")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
}

/// Shell-facing search panel; the shell only depends on the `Panel` contract.
pub struct SearchPanel;

impl Panel for SearchPanel {
    fn id(&self) -> &'static str {
        "search:main"
    }

    fn title(&self) -> &'static str {
        "Search"
    }

    fn render(&self, state: &Shared) -> AnyElement {
        search_panel(state).into_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{SYMBOLS, SymbolKind, matches};

    #[test]
    fn local_filter_combines_text_and_kind() {
        assert!(matches(&SYMBOLS[0], "MAP", SymbolKind::Function));
        assert!(!matches(&SYMBOLS[0], "map", SymbolKind::Type));
        assert!(!matches(&SYMBOLS[0], "missing", SymbolKind::All));
    }
}

//! QRUSH IA design surface. The conversation is static sample data and no
//! control claims to call a model, edit files or apply changes.

use qrush_ui::controls::{button, input};
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::chrome::section_header;
use qrush_ui::icons::{COMMAND, PLAY, ZAP, icon};
use qrush_ui::tokens;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AssistantMode {
    Ask,
    Agent,
    Review,
}

fn sample_badge() -> impl IntoElement {
    view()
        .px_2()
        .py_1()
        .rounded_sm()
        .bg(|| tokens::accent())
        .child(
            text("Datos de ejemplo")
                .text_xs()
                .text_color(|| tokens::foreground()),
        )
}

fn mode_button(
    mode: AssistantMode,
    label: &'static str,
    current: Signal<AssistantMode>,
) -> impl IntoElement {
    button()
        .on_press(move || current.set(mode))
        .selected(move || current.get() == mode)
        .accessibility_label(format!("Modo {label}"))
        .h(px(48.0))
        .flex_1()
        .rounded_md()
        .border_1()
        .border_color(move || {
            if current.get() == mode {
                tokens::primary()
            } else {
                tokens::border()
            }
        })
        .bg(move || {
            if current.get() == mode {
                tokens::accent()
            } else {
                tokens::background()
            }
        })
        .child(text(label).text_sm().text_color(|| tokens::foreground()))
}

fn message(author: &'static str, body: &'static str, assistant: bool) -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(|| tokens::border())
        .bg(move || {
            if assistant {
                tokens::accent()
            } else {
                tokens::background()
            }
        })
        .child(
            text(author)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| tokens::muted_foreground()),
        )
        .child(text(body).text_sm().text_color(|| tokens::foreground()))
}

fn tool_card() -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::background())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(icon(PLAY, 14.0).text_color(|| tokens::primary()))
                .child(
                    text("cargo check --workspace")
                        .text_sm()
                        .text_color(|| tokens::foreground()),
                )
                .child(view().flex_1())
                .child(
                    text("SIMULACIÓN")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
        .child(
            text("Tarjeta visual de una herramienta. No se ha ejecutado ningún comando.")
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

pub fn assistant_panel(_state: &Shared) -> impl IntoElement {
    let mode = signal(AssistantMode::Ask);
    let draft = signal(String::new());

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .p_3()
                .border_b_1()
                .border_color(|| tokens::border())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icon(ZAP, 18.0).text_color(|| tokens::primary()))
                        .child(text("QRUSH IA").text_sm().font_weight(FontWeight::SEMIBOLD)),
                )
                .child(sample_badge()),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .p_2()
                .child(mode_button(AssistantMode::Ask, "Ask", mode))
                .child(mode_button(AssistantMode::Agent, "Agent", mode))
                .child(mode_button(AssistantMode::Review, "Review", mode)),
        )
        .child(
            scroll().flex_1().child(
                view()
                    .flex_col()
                    .gap_3()
                    .p_3()
                    .child(section_header("SESIÓN DE DISEÑO"))
                    .child(message("TÚ", "¿Dónde se guarda el layout del workspace?", false))
                    .child(message(
                        "QRUSH IA",
                        "El diseño previsto usa un DockAreaLayout y un PanelId estable para cada panel.",
                        true,
                    ))
                    .child(tool_card())
                    .child(message(
                        "QRUSH IA",
                        "Esta conversación es contenido de ejemplo para validar densidad, scroll y estados vacíos.",
                        true,
                    )),
            ),
        )
        .child(
            view()
                .flex_col()
                .gap_2()
                .p_3()
                .border_t_1()
                .border_color(|| tokens::border())
                .child(
                    input()
                        .value(move || draft.get())
                        .on_change(move |value: &str| draft.set(value.to_string()))
                        .placeholder("Describe una tarea para QRUSH IA…")
                        .label("Borrador para QRUSH IA; no se envía")
                        .min_h_12()
                        .px_3()
                        .rounded_md()
                        .border_1()
                        .border_color(|| tokens::border())
                        .bg(|| tokens::background())
                        .text_color(|| tokens::foreground()),
                )
                .child(
                    button()
                        .disabled(true)
                        .accessibility_label("Enviar a QRUSH IA; backend no conectado")
                        .h(px(48.0))
                        .rounded_md()
                        .bg(|| tokens::primary())
                        .opacity(0.45)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .child(icon(COMMAND, 14.0).text_color(|| tokens::primary_foreground()))
                                .child(
                                    text("Enviar · backend pendiente")
                                        .text_sm()
                                        .text_color(|| tokens::primary_foreground()),
                                ),
                        ),
                ),
        )
}

pub struct AssistantPanel;

impl Panel for AssistantPanel {
    fn id(&self) -> &'static str {
        "assistant:main"
    }
    fn title(&self) -> &'static str {
        "QRUSH IA"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        assistant_panel(state).into_element()
    }
}

//! Workspace settings: real local preferences and explicit placeholders
//! for options that still require a runner or another backend.

use qrush_ui::controls::button;
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::{Shared, TouchMode, WorkspaceCommand};
use qrush_ui::chrome::section_header;
use qrush_ui::tokens;

fn preset_button(state: &Shared, preset: u8, label: &'static str) -> impl IntoElement {
    let st = state.clone();
    button()
        .on_press(move || st.workspace_command(WorkspaceCommand::ApplyPreset(preset)))
        .accessibility_label(format!("Aplicar preset {preset}"))
        .h(px(48.0))
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::accent())
        .child(text(label).text_sm().text_color(|| tokens::foreground()))
}

fn touch_button(state: &Shared, mode: TouchMode, label: &'static str) -> impl IntoElement {
    let current = state.touch_mode;
    button()
        .on_press(move || current.set(mode))
        .accessibility_label(format!("Modo táctil {label}"))
        .h(px(48.0))
        .px_3()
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
                tokens::sidebar()
            }
        })
        .child(text(label).text_sm().text_color(|| tokens::foreground()))
}

fn backend_option(label: &'static str) -> impl IntoElement {
    view()
        .h(px(48.0))
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            text(label)
                .text_sm()
                .text_color(|| tokens::muted_foreground()),
        )
        .child(
            button()
                .disabled(true)
                .accessibility_label(format!("{label}: pendiente de backend"))
                .h(px(40.0))
                .px_3()
                .rounded_md()
                .bg(|| tokens::sidebar())
                .child(
                    text("Pendiente")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
}

pub fn settings_panel(state: &Shared) -> impl IntoElement {
    let st_appearance = state.clone();
    scroll().flex_1().child(
        view()
            .flex_col()
            .gap_4()
            .p_4()
            .bg(|| tokens::sidebar())
            .child(section_header("AJUSTES"))
            .child(
                view()
                    .flex_col()
                    .gap_2()
                    .child(section_header("WORKSPACE"))
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(preset_button(state, 1, "1 · Enfoque"))
                            .child(preset_button(state, 2, "2 · Editor + Terminal"))
                            .child(preset_button(state, 3, "3 · Completo")),
                    )
                    .child(
                        button()
                            .on_press(move || {
                                st_appearance.open_panel(SharedString::from("appearance:main"));
                            })
                            .accessibility_label("Abrir Glass Studio")
                            .h(px(48.0))
                            .px_3()
                            .rounded_md()
                            .bg(|| tokens::accent())
                            .child(
                                text("Abrir Glass Studio")
                                    .text_sm()
                                    .text_color(|| tokens::foreground()),
                            ),
                    ),
            )
            .child(
                view()
                    .flex_col()
                    .gap_2()
                    .child(section_header("INTERACCIÓN"))
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(touch_button(state, TouchMode::Auto, "Auto"))
                            .child(touch_button(state, TouchMode::Touch, "Táctil")),
                    ),
            )
            .child(
                view()
                    .flex_col()
                    .gap_1()
                    .child(section_header("RUNNER Y EDITOR"))
                    .child(backend_option("Perfil de compilación"))
                    .child(backend_option("Clippy / análisis"))
                    .child(backend_option("Autosave"))
                    .child(backend_option("LSP externo")),
            )
            .child(
                view()
                    .flex_col()
                    .gap_1()
                    .child(section_header("ATAJOS"))
                    .child(
                        text("mod+1/2/3 · Presets")
                            .text_sm()
                            .text_color(|| tokens::muted_foreground()),
                    )
                    .child(
                        text("mod+B · Explorer")
                            .text_sm()
                            .text_color(|| tokens::muted_foreground()),
                    )
                    .child(
                        text("mod+J · Terminal")
                            .text_sm()
                            .text_color(|| tokens::muted_foreground()),
                    )
                    .child(
                        text("mod+P · Paleta de comandos")
                            .text_sm()
                            .text_color(|| tokens::muted_foreground()),
                    ),
            ),
    )
}

pub struct SettingsPanel;

impl Panel for SettingsPanel {
    fn id(&self) -> &'static str {
        "settings:main"
    }
    fn title(&self) -> &'static str {
        "Ajustes"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        settings_panel(state).into_element()
    }
}

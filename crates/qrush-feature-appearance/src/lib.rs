//! Appearance panel: real, token-backed glass and ambient background
//! preferences shared by the workspace shell.

use qrush_ui::controls::button;
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::{MeshPreset, Shared};
use qrush_ui::chrome::section_header;
use qrush_ui::tokens;

fn float_options(
    title: &'static str,
    value: Signal<f32>,
    options: &'static [(f32, &'static str)],
) -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .child(section_header(title))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .children(options.iter().map(|(option, label)| {
                    let label = *label;
                    let option = *option;
                    button()
                        .on_press(move || value.set(option))
                        .accessibility_label(format!("{title}: {label}"))
                        .h(px(48.0))
                        .px_3()
                        .rounded_md()
                        .border_1()
                        .border_color(move || {
                            if value.get() == option {
                                tokens::primary()
                            } else {
                                tokens::border()
                            }
                        })
                        .bg(move || {
                            if value.get() == option {
                                tokens::accent()
                            } else {
                                tokens::sidebar()
                            }
                        })
                        .child(text(label).text_sm().text_color(|| tokens::foreground()))
                        .into_element()
                })),
        )
}

fn mesh_options(value: Signal<MeshPreset>) -> impl IntoElement {
    let options = [
        (MeshPreset::Mono, "Mono"),
        (MeshPreset::Bruma, "Bruma"),
        (MeshPreset::Puro, "Puro"),
    ];
    view()
        .flex_col()
        .gap_2()
        .child(section_header("MESH / FONDO"))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .children(options.into_iter().map(|(preset, label)| {
                    button()
                        .on_press(move || value.set(preset))
                        .accessibility_label(format!("Fondo {label}"))
                        .h(px(48.0))
                        .px_3()
                        .rounded_md()
                        .border_1()
                        .border_color(move || {
                            if value.get() == preset {
                                tokens::primary()
                            } else {
                                tokens::border()
                            }
                        })
                        .bg(move || {
                            if value.get() == preset {
                                tokens::accent()
                            } else {
                                tokens::sidebar()
                            }
                        })
                        .child(text(label).text_sm().text_color(|| tokens::foreground()))
                        .into_element()
                })),
        )
}

pub fn appearance_panel(state: &Shared) -> impl IntoElement {
    scroll().flex_1().child(
        view()
            .flex_col()
            .gap_4()
            .p_4()
            .bg(|| tokens::sidebar())
            .child(section_header("GLASS STUDIO"))
            .child(
                text("Ajusta las superficies del workspace. Los cambios se guardan con el layout.")
                    .text_sm()
                    .text_color(|| tokens::muted_foreground()),
            )
            .child(float_options(
                "BLUR / PROFUNDIDAD",
                state.glass_blur,
                &[
                    (10.0, "10 · Sutil"),
                    (22.0, "22 · Estándar"),
                    (36.0, "36 · Intenso"),
                ],
            ))
            .child(float_options(
                "OPACIDAD",
                state.glass_alpha,
                &[(0.25, "25%"), (0.42, "42%"), (0.62, "62%")],
            ))
            .child(mesh_options(state.mesh_preset)),
    )
}

pub struct AppearancePanel;

impl Panel for AppearancePanel {
    fn id(&self) -> &'static str {
        "appearance:main"
    }
    fn title(&self) -> &'static str {
        "Apariencia"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        appearance_panel(state).into_element()
    }
}

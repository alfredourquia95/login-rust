use nsh_base::theme;
use nsh_core::prelude::*;
use qrush_bridge::state::{MeshPreset, Shared, WorkspaceCommand};
use qrush_ui::chrome::icon_button;
use qrush_ui::controls::button;
use qrush_ui::icons::{COMMAND, GIT_BRANCH, PLAY, icon};
use qrush_ui::tokens;

fn preset_button(state: &Shared, preset: u8) -> impl IntoElement {
    let st = state.clone();
    button()
        .on_press(move || st.workspace_command(WorkspaceCommand::ApplyPreset(preset)))
        .accessibility_label(format!("Workspace preset {preset}"))
        .test_id(match preset {
            1 => "workspace-preset-1",
            2 => "workspace-preset-2",
            _ => "workspace-preset-3",
        })
        .w(px(48.0))
        .h(px(48.0))
        .items_center()
        .justify_center()
        .rounded_md()
        .bg(|| tokens::accent())
        .child(
            text(preset.to_string())
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| tokens::foreground()),
        )
}

fn title_bar_surface(state: &Shared, blur: f32) -> impl IntoElement {
    let st_split = state.clone();
    let st_run = state.clone();
    let pty_session = state.pty_session;
    let alpha = state.glass_alpha;

    view()
        .h(px(56.0))
        .flex_row()
        .items_center()
        .gap_1()
        .px_2()
        .border_b_1()
        .border_color(|| tokens::border())
        .bg(move || tokens::sidebar().opacity(alpha.get()))
        .backdrop_blur(px(blur))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .px_2()
                .child(icon(COMMAND, 18.0).text_color(|| tokens::primary()))
                .child(
                    text("QRUSH IDE")
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(|| tokens::foreground()),
                )
                .child(dynamic(|| {
                    (window().width >= px(820.0)).then(|| {
                        text("RUST-NATIVE WORKSPACE")
                            .text_xs()
                            .text_color(|| tokens::muted_foreground())
                    })
                })),
        )
        .child(dynamic(|| {
            (window().width >= px(680.0)).then(|| {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .child(icon(GIT_BRANCH, 14.0).text_color(|| tokens::muted_foreground()))
                    .child(
                        text("main")
                            .text_xs()
                            .text_color(|| tokens::muted_foreground()),
                    )
            })
        }))
        .child(view().flex_1())
        .child(preset_button(state, 1))
        .child(preset_button(state, 2))
        .child(preset_button(state, 3))
        .child(
            button()
                .on_press(move || {
                    st_split.workspace_command(WorkspaceCommand::ToggleSplitEditor);
                })
                .accessibility_label("Toggle split editor")
                .test_id("toggle-split-editor")
                .h(px(48.0))
                .px_3()
                .rounded_md()
                .bg(|| tokens::accent())
                .child(text("Split").text_xs().text_color(|| tokens::foreground())),
        )
        .child(
            button()
                .on_press(move || st_run.run_project())
                .disabled(move || pty_session.get().is_none())
                .accessibility_label("Compilar y ejecutar el proyecto")
                .h(px(48.0))
                .px_3()
                .rounded_md()
                .bg(|| tokens::primary())
                .opacity(move || {
                    if pty_session.get().is_none() {
                        0.5_f32
                    } else {
                        1.0_f32
                    }
                })
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icon(PLAY, 14.0).text_color(|| tokens::primary_foreground()))
                        .child(dynamic(|| {
                            (window().width >= px(600.0)).then(|| {
                                text("Compilar")
                                    .text_xs()
                                    .text_color(|| tokens::primary_foreground())
                            })
                        })),
                ),
        )
        .child(icon_button(COMMAND, "Command palette", || false, {
            let st = state.clone();
            move || st.palette_open.set(true)
        }))
}

pub fn title_bar(state: &Shared) -> impl IntoElement {
    let st = state.clone();
    dynamic(move || title_bar_surface(&st, st.glass_blur.get()).into_element())
}

fn orb(color: AdaptiveColor, x: f32, y: f32, size: f32, opacity: f32) -> impl IntoElement {
    view()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .bg_radial()
        .gradient_from(color.opacity(opacity))
        .gradient_to(AdaptiveColor::TRANSPARENT)
}

pub fn ambient_background(state: &Shared) -> impl IntoElement {
    let preset = state.mesh_preset;
    dynamic(move || {
        let primary = tokens::primary();
        let secondary = theme().secondary;
        let tertiary = theme().color("tertiary").unwrap_or_else(|| theme().accent);
        let orbs: Vec<AnyElement> = match preset.get() {
            MeshPreset::Puro => Vec::new(),
            MeshPreset::Mono => vec![
                orb(primary, 48.0, 32.0, 280.0, 0.16).into_element(),
                orb(secondary, 520.0, 360.0, 240.0, 0.10).into_element(),
            ],
            MeshPreset::Bruma => vec![
                orb(primary, 48.0, 32.0, 280.0, 0.18).into_element(),
                orb(secondary, 520.0, 360.0, 240.0, 0.12).into_element(),
                orb(tertiary, 760.0, 48.0, 200.0, 0.12).into_element(),
                orb(tokens::accent(), 300.0, 520.0, 220.0, 0.10).into_element(),
            ],
        };
        view()
            .absolute()
            .w_full()
            .h_full()
            .children(orbs)
            .into_element()
    })
}

//! Source-control sidebar: read-only sample branches, changes and staged
//! files. Every action that needs a Git backend is disabled; this crate never
//! executes Git, changes a branch, stages a file or creates a commit.
//!
//! Motion inventory: all controls expose native hover, pressed, focus and
//! disabled styles, with disabled winning over interaction. Data is static:
//! there is no selection, arriving content, overlay, layout, gesture, loading
//! or live motion, so reduced-motion behavior is identical.

use qrush_ui::controls::{button, input};
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::icons::{GIT_BRANCH, icon};
use qrush_ui::tokens;

#[derive(Clone, Copy)]
enum ChangeStatus {
    Modified,
    Untracked,
}

impl ChangeStatus {
    fn code(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Untracked => "U",
        }
    }

    fn color(self) -> AdaptiveColor {
        match self {
            Self::Modified => tokens::git_modified(),
            Self::Untracked => tokens::git_untracked(),
        }
    }
}

struct ChangeSpec {
    path: &'static str,
    status: ChangeStatus,
}

struct BranchSpec {
    name: &'static str,
    detail: &'static str,
    current: bool,
}

const CHANGES: &[ChangeSpec] = &[
    ChangeSpec {
        path: "crates/qrush-core/src/lib.rs",
        status: ChangeStatus::Modified,
    },
    ChangeSpec {
        path: "crates/qrush-app/src/main.rs",
        status: ChangeStatus::Untracked,
    },
];

const STAGED: &[ChangeSpec] = &[ChangeSpec {
    path: "Cargo.toml",
    status: ChangeStatus::Modified,
}];

const BRANCHES: &[BranchSpec] = &[
    BranchSpec {
        name: "main",
        detail: "activa",
        current: true,
    },
    BranchSpec {
        name: "feat/touch-panels",
        detail: "2 por delante",
        current: false,
    },
    BranchSpec {
        name: "fix/android-focus",
        detail: "hace 1 d",
        current: false,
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
                .child(icon(GIT_BRANCH, 18.0).text_color(|| tokens::primary()))
                .child(
                    text("CONTROL DE CÓDIGO FUENTE")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
        .child(sample_badge())
}

fn section_header(title: &'static str, count: usize) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_2()
        .min_h_12()
        .child(
            text(title)
                .text_sm()
                .text_color(|| tokens::muted_foreground()),
        )
        .child(
            text(count.to_string())
                .text_xs()
                .text_color(|| tokens::foreground()),
        )
}

fn disabled_action(label: &'static str, accessibility_label: &'static str) -> impl IntoElement {
    button()
        .disabled(true)
        .accessibility_label(accessibility_label)
        .accessibility_hint("Disponible cuando se conecte el backend Git")
        .w_full()
        .min_h_12()
        .items_center()
        .justify_center()
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::primary())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()).opacity(0.75))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .disabled_style(|style| style.opacity(0.4))
        .child(
            text(label)
                .text_sm()
                .text_color(|| tokens::primary_foreground()),
        )
}

fn change_row(change: &'static ChangeSpec, action: &'static str) -> impl IntoElement {
    let status = change.status;
    let accessibility_label = format!("{action} {} (deshabilitado)", change.path);

    button()
        .disabled(true)
        .accessibility_label(accessibility_label)
        .accessibility_hint("Disponible cuando se conecte el backend Git")
        .w_full()
        .min_h_12()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(|| tokens::border())
        .bg(|| tokens::background())
        .hover(|style| style.bg(|| tokens::accent()))
        .active(|style| style.bg(|| tokens::accent()).opacity(0.75))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
        .disabled_style(|style| style.opacity(0.45))
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    text(status.code())
                        .text_sm()
                        .text_color(move || status.color()),
                )
                .child(
                    text(change.path)
                        .text_sm()
                        .text_color(|| tokens::foreground()),
                ),
        )
        .child(
            text(action)
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

fn changes_section(
    title: &'static str,
    changes: &'static [ChangeSpec],
    action: &'static str,
) -> impl IntoElement {
    view()
        .flex_col()
        .gap_1()
        .p_2()
        .border_b_1()
        .border_color(|| tokens::sidebar_border())
        .child(section_header(title, changes.len()))
        .children(
            changes
                .iter()
                .map(move |change| change_row(change, action).into_element()),
        )
}

fn branch_row(branch: &'static BranchSpec) -> impl IntoElement {
    let accessibility_label = format!(
        "Cambiar a rama {} (deshabilitado){}",
        branch.name,
        if branch.current { ", rama activa" } else { "" }
    );

    button()
        .disabled(true)
        .selected(branch.current)
        .accessibility_label(accessibility_label)
        .accessibility_hint("Disponible cuando se conecte el backend Git")
        .w_full()
        .min_h_12()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .px_3()
        .py_2()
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
        .disabled_style(|style| style.opacity(0.45))
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap_2()
                .child(icon(GIT_BRANCH, 16.0).text_color(|| tokens::foreground()))
                .child(
                    text(branch.name)
                        .text_sm()
                        .text_color(|| tokens::foreground()),
                ),
        )
        .child(
            text(branch.detail)
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

fn branches_section() -> impl IntoElement {
    view()
        .flex_col()
        .gap_1()
        .p_2()
        .child(section_header("Ramas", BRANCHES.len()))
        .children(
            BRANCHES
                .iter()
                .map(|branch| branch_row(branch).into_element()),
        )
}

fn commit_section() -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .p_3()
        .border_b_1()
        .border_color(|| tokens::sidebar_border())
        .child(
            input()
                .disabled(true)
                .placeholder("Mensaje de commit")
                .label("Mensaje de commit (deshabilitado)")
                .text_base()
                .min_h_12()
                .px_3()
                .rounded_md()
                .border_1()
                .border_color(|| tokens::border())
                .bg(|| tokens::background())
                .text_color(|| tokens::foreground())
                .focus_visible(|style| style.outline(px(2.0)).outline_color(|| tokens::primary()))
                .disabled_style(|style| style.opacity(0.4)),
        )
        .child(disabled_action(
            "Commit",
            "Crear commit con archivos preparados (deshabilitado)",
        ))
        .child(
            text("Las acciones Git se habilitarán con VcsPort.")
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

pub fn git_panel(_state: &Shared) -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(header())
        .child(
            scroll().flex_1().child(
                view()
                    .flex_col()
                    .child(commit_section())
                    .child(changes_section("Cambios", CHANGES, "Preparar"))
                    .child(changes_section("Preparados", STAGED, "Quitar"))
                    .child(branches_section()),
            ),
        )
        .child(
            view()
                .p_3()
                .border_t_1()
                .border_color(|| tokens::sidebar_border())
                .child(
                    text("QRUSH · solo lectura; no se ejecuta Git")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
}

/// Shell-facing source-control panel; all backend actions remain disabled.
pub struct GitPanel;

impl Panel for GitPanel {
    fn id(&self) -> &'static str {
        "git:main"
    }

    fn title(&self) -> &'static str {
        "Control de Código Fuente"
    }

    fn render(&self, state: &Shared) -> AnyElement {
        git_panel(state).into_element()
    }
}

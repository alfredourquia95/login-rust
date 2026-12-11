//! Ubuntu Files design surface backed only by a bounded sample tree.

use nsh_base::button;
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::icons::{CHEVRON_RIGHT, FILES, SEARCH, icon};
use qrush_ui::tokens;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Grid,
    List,
}

struct Entry {
    name: &'static str,
    path: &'static str,
    parent: &'static str,
    directory: bool,
    hidden: bool,
    meta: &'static str,
}

const ENTRIES: &[Entry] = &[
    Entry {
        name: "Projects",
        path: "~/Projects",
        parent: "~",
        directory: true,
        hidden: false,
        meta: "3 proyectos Rust",
    },
    Entry {
        name: "Documents",
        path: "~/Documents",
        parent: "~",
        directory: true,
        hidden: false,
        meta: "Notas y specs",
    },
    Entry {
        name: "README.md",
        path: "~/README.md",
        parent: "~",
        directory: false,
        hidden: false,
        meta: "Markdown · 8 KB",
    },
    Entry {
        name: ".profile",
        path: "~/.profile",
        parent: "~",
        directory: false,
        hidden: true,
        meta: "Shell · 2 KB",
    },
    Entry {
        name: "qrush-ide",
        path: "~/Projects/qrush-ide",
        parent: "~/Projects",
        directory: true,
        hidden: false,
        meta: "Workspace Rust",
    },
    Entry {
        name: "hello-rust",
        path: "~/Projects/hello-rust",
        parent: "~/Projects",
        directory: true,
        hidden: false,
        meta: "Cargo project",
    },
    Entry {
        name: "notes.md",
        path: "~/Projects/notes.md",
        parent: "~/Projects",
        directory: false,
        hidden: false,
        meta: "Markdown · 4 KB",
    },
    Entry {
        name: "src",
        path: "~/Projects/qrush-ide/src",
        parent: "~/Projects/qrush-ide",
        directory: true,
        hidden: false,
        meta: "Código fuente",
    },
    Entry {
        name: "Cargo.toml",
        path: "~/Projects/qrush-ide/Cargo.toml",
        parent: "~/Projects/qrush-ide",
        directory: false,
        hidden: false,
        meta: "TOML · 2 KB",
    },
];

fn view_button(mode: ViewMode, label: &'static str, current: Signal<ViewMode>) -> impl IntoElement {
    button()
        .on_press(move || current.set(mode))
        .selected(move || current.get() == mode)
        .accessibility_label(format!("Vista {label}"))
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
                tokens::background()
            }
        })
        .child(text(label).text_xs().text_color(|| tokens::foreground()))
}

fn disabled_action(label: &'static str) -> impl IntoElement {
    button()
        .disabled(true)
        .accessibility_label(format!("{label}; requiere backend Ubuntu"))
        .h(px(48.0))
        .px_3()
        .rounded_md()
        .bg(|| tokens::accent())
        .opacity(0.45)
        .child(
            text(label)
                .text_xs()
                .text_color(|| tokens::muted_foreground()),
        )
}

fn entry_view(
    entry: &'static Entry,
    path: Signal<String>,
    selected: Signal<String>,
    mode: ViewMode,
) -> impl IntoElement {
    let is_selected = selected.get() == entry.path;
    let width = if mode == ViewMode::Grid {
        px(156.0)
    } else {
        px(0.0)
    };
    let name = entry.name;
    button()
        .on_press(move || {
            selected.set(entry.path.to_string());
            if entry.directory {
                path.set(entry.path.to_string());
            }
        })
        .accessibility_label(format!("Abrir {name}"))
        .selected(is_selected)
        .h(px(72.0))
        .when(mode == ViewMode::Grid, |button| button.w(width))
        .when(mode == ViewMode::List, |button| button.w_full())
        .px_3()
        .rounded_lg()
        .border_1()
        .border_color(move || {
            if selected.get() == entry.path {
                tokens::primary()
            } else {
                tokens::border()
            }
        })
        .bg(|| tokens::background())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    icon(
                        if entry.directory {
                            FILES
                        } else {
                            CHEVRON_RIGHT
                        },
                        18.0,
                    )
                    .text_color(|| tokens::primary()),
                )
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .gap_1()
                        .child(text(name).text_sm().text_color(|| tokens::foreground()))
                        .child(
                            text(entry.meta)
                                .text_xs()
                                .text_color(|| tokens::muted_foreground()),
                        ),
                ),
        )
}

pub fn ubuntu_panel(_state: &Shared) -> impl IntoElement {
    let path = signal("~".to_string());
    let selected = signal("~/Projects".to_string());
    let mode = signal(ViewMode::Grid);
    let show_hidden = signal(false);
    let st_back = path;

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .p_3()
                .border_b_1()
                .border_color(|| tokens::border())
                .child(icon(FILES, 18.0).text_color(|| tokens::primary()))
                .child(
                    text("Ubuntu Files")
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(view().flex_1())
                .child(
                    text("Datos de ejemplo")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .p_2()
                .child(
                    button()
                        .on_press(move || {
                            if st_back.get() != "~" {
                                st_back.set("~".to_string());
                            }
                        })
                        .disabled(move || path.get() == "~")
                        .accessibility_label("Volver a home")
                        .h(px(48.0))
                        .px_3()
                        .rounded_md()
                        .bg(|| tokens::accent())
                        .child(
                            text("~ / Home")
                                .text_sm()
                                .text_color(|| tokens::foreground()),
                        ),
                )
                .child(dynamic(move || {
                    let current = path.get();
                    text(current)
                        .text_sm()
                        .text_color(|| tokens::muted_foreground())
                }))
                .child(view().flex_1())
                .child(view_button(ViewMode::Grid, "Grid", mode))
                .child(view_button(ViewMode::List, "Lista", mode)),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .px_3()
                .pb_2()
                .child(icon(SEARCH, 14.0).text_color(|| tokens::muted_foreground()))
                .child(
                    button()
                        .on_press(move || show_hidden.set(!show_hidden.get()))
                        .selected(move || show_hidden.get())
                        .accessibility_label("Mostrar archivos ocultos")
                        .h(px(48.0))
                        .px_3()
                        .rounded_md()
                        .bg(|| tokens::accent())
                        .child(
                            text("Ocultos")
                                .text_xs()
                                .text_color(|| tokens::foreground()),
                        ),
                )
                .child(view().flex_1())
                .child(disabled_action("Nueva carpeta"))
                .child(disabled_action("Papelera")),
        )
        .child(scroll().flex_1().child(dynamic(move || {
            let current_path = path.get();
            let current_mode = mode.get();
            let mut entries: Vec<AnyElement> = ENTRIES
                .iter()
                .filter(|entry| entry.parent == current_path)
                .filter(|entry| show_hidden.get() || !entry.hidden)
                .map(|entry| entry_view(entry, path, selected, current_mode).into_element())
                .collect();
            if entries.is_empty() {
                entries.push(
                    view()
                        .p_4()
                        .child(
                            text("Carpeta vacía en los datos de ejemplo")
                                .text_sm()
                                .text_color(|| tokens::muted_foreground()),
                        )
                        .into_element(),
                );
            }
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .p_3()
                .children(entries)
                .into_element()
        })))
        .child(
            view()
                .p_3()
                .border_t_1()
                .border_color(|| tokens::border())
                .child(
                    text("Vista de diseño: no se accede al rootfs ni se modifican archivos.")
                        .text_xs()
                        .text_color(|| tokens::muted_foreground()),
                ),
        )
}

pub struct UbuntuPanel;

impl Panel for UbuntuPanel {
    fn id(&self) -> &'static str {
        "ubuntu:main"
    }
    fn title(&self) -> &'static str {
        "Ubuntu Files"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        ubuntu_panel(state).into_element()
    }
}

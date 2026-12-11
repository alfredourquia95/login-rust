use std::rc::Rc;

use nsh_base::dock::{
    DockArea, DockAreaApi, DockAreaEvent, DockAreaLayout, DockDropIndicator, DockPanel,
    DockPanelOptions, DockPlacement, DockTab, PanelId, dock_area,
};
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use qrush_bridge::Panel;
use qrush_bridge::state::{
    EditorPane, MeshPreset, Shared, TerminalLayout, TouchMode, WorkspaceCommand,
};
use qrush_bridge::workspace::{enforce_region_limit, layout_to_json};
use qrush_ui::chrome::{empty_state, icon_button};
use qrush_ui::icons::X;
use qrush_ui::tokens;

pub type PresetLayout = Rc<dyn Fn(u8) -> DockAreaLayout>;

pub const WORKSPACE_STORAGE_KEY: &str = "qrush.workspace.layout.v1";
const BLUR_STORAGE_KEY: &str = "qrush.appearance.blur.v1";
const ALPHA_STORAGE_KEY: &str = "qrush.appearance.alpha.v1";
const MESH_STORAGE_KEY: &str = "qrush.appearance.mesh.v1";
const TOUCH_STORAGE_KEY: &str = "qrush.appearance.touch.v1";
const TERMINAL_VISIBLE_STORAGE_KEY: &str = "qrush.workspace.terminal-visible.v1";
const TERMINAL_LAYOUT_STORAGE_KEY: &str = "qrush.workspace.terminal-layout.v1";
const SPLIT_EDITOR_STORAGE_KEY: &str = "qrush.workspace.split-editor.v1";

pub fn restore_appearance(state: &Shared) {
    if let Some(blur) =
        Storage::get_item(BLUR_STORAGE_KEY).and_then(|value| value.parse::<f32>().ok())
    {
        if blur.is_finite() && blur >= 0.0 {
            state.glass_blur.set(blur);
        }
    }
    if let Some(alpha) =
        Storage::get_item(ALPHA_STORAGE_KEY).and_then(|value| value.parse::<f32>().ok())
    {
        if alpha.is_finite() && (0.0..=1.0).contains(&alpha) {
            state.glass_alpha.set(alpha);
        }
    }
    if let Some(preset) = Storage::get_item(MESH_STORAGE_KEY) {
        let preset = match preset.as_str() {
            "mono" => MeshPreset::Mono,
            "puro" => MeshPreset::Puro,
            _ => MeshPreset::Bruma,
        };
        state.mesh_preset.set(preset);
    }
    if let Some(mode) = Storage::get_item(TOUCH_STORAGE_KEY) {
        state.touch_mode.set(if mode == "touch" {
            TouchMode::Touch
        } else {
            TouchMode::Auto
        });
    }
    if let Some(visible) = Storage::get_item(TERMINAL_VISIBLE_STORAGE_KEY) {
        state.terminal_visible.set(visible == "true");
    }
    if let Some(layout) = Storage::get_item(TERMINAL_LAYOUT_STORAGE_KEY) {
        state.terminal_layout.set(match layout.as_str() {
            "half" => TerminalLayout::Half,
            "full" => TerminalLayout::Full,
            _ => TerminalLayout::Side,
        });
    }
    if let Some(split) = Storage::get_item(SPLIT_EDITOR_STORAGE_KEY) {
        state.split_editor.set(split == "true");
    }
}

fn panel_placement(id: &str) -> (DockPlacement, Points) {
    match id {
        "explorer:main" | "git:main" | "search:main" | "appearance:main" | "debug:main" => {
            (DockPlacement::Left, px(208.0))
        }
        "editor:primary" | "editor:secondary" => (DockPlacement::Center, px(0.0)),
        _ => (DockPlacement::Right, px(320.0)),
    }
}

fn close_editor(state: &Shared, _api: &DockAreaApi) {
    state.split_editor.set(false);
    state.focused_editor.set(EditorPane::Primary);
    state.focus_panel(SharedString::from("editor:primary"));
}

fn open_secondary_editor(state: &Shared, api: &DockAreaApi) {
    if state.secondary_file.get().is_none() {
        state.secondary_file.set(state.active_file.get());
    }
    state.split_editor.set(true);
    if let Some(group) = api.group_of(PanelId::from("editor:primary")) {
        api.split_at(group, PanelId::from("editor:secondary"), Placement::Right);
    } else {
        api.add_panel(PanelId::from("editor:secondary"), None, None);
    }
    api.select_panel(PanelId::from("editor:secondary"));
    state.split_editor.set(true);
    state.focused_editor.set(EditorPane::Secondary);
    state.focus_panel(SharedString::from("editor:secondary"));
}

fn execute_command(state: &Shared, api: &DockAreaApi, command: WorkspaceCommand) {
    match command {
        WorkspaceCommand::OpenPanel(id) if id.as_str() == "editor:secondary" => {
            open_secondary_editor(state, api);
        }
        WorkspaceCommand::OpenPanel(id) => {
            if id.as_str() == "terminal:main" {
                state.terminal_visible.set(true);
            } else if id.as_str() == "editor:primary" {
                api.toggle_zoom(None);
            }
            let (placement, size) = panel_placement(id.as_str());
            api.add_panel(id.clone().into(), Some(placement), Some(size));
            api.select_panel(id.clone().into());
            if placement != DockPlacement::Center {
                api.set_dock_open(placement, true);
            }
            if id.as_str() == "terminal:main" {
                state.terminal_visible.set(true);
            }
            state.focus_panel(id);
        }
        WorkspaceCommand::ClosePanel(id) => {
            if id.as_str() == "editor:secondary" {
                close_editor(state, api);
            } else if id.as_str() == "terminal:main" {
                state.terminal_visible.set(false);
            } else {
                api.close_panel(id.clone().into());
            }
        }
        WorkspaceCommand::SetTerminalLayout(layout) => {
            state.terminal_visible.set(true);
            api.toggle_zoom(None);
            match layout {
                TerminalLayout::Side => {
                    api.add_panel(
                        PanelId::from("terminal:main"),
                        Some(DockPlacement::Right),
                        Some(px(320.0)),
                    );
                    api.set_dock_open(DockPlacement::Right, true);
                }
                TerminalLayout::Half => {
                    if let Some(group) = api.group_of(PanelId::from("editor:primary")) {
                        api.split_at(group, PanelId::from("terminal:main"), Placement::Right);
                    } else {
                        api.add_panel(PanelId::from("terminal:main"), None, None);
                    }
                }
                TerminalLayout::Full => {
                    if let Some(group) = api.group_of(PanelId::from("terminal:main")) {
                        api.toggle_zoom(Some(group));
                    } else {
                        api.add_panel(PanelId::from("terminal:main"), None, None);
                        if let Some(group) = api.group_of(PanelId::from("terminal:main")) {
                            api.toggle_zoom(Some(group));
                        }
                    }
                }
            }
            api.select_panel(PanelId::from("terminal:main"));
            state.terminal_visible.set(true);
            state.terminal_layout.set(layout);
            state.focus_panel(SharedString::from("terminal:main"));
        }
        WorkspaceCommand::ToggleSplitEditor => {
            if state.split_editor.get() {
                close_editor(state, api);
            } else {
                open_secondary_editor(state, api);
            }
        }
        WorkspaceCommand::SwapEditors => {
            if state.split_editor.get() {
                state.swap_editors();
            }
        }
        WorkspaceCommand::CloseSecondaryEditor => close_editor(state, api),
        WorkspaceCommand::ApplyPreset(_) => {}
    }
}

pub fn workspace_dock(
    state: &Shared,
    panels: Rc<Vec<Box<dyn Panel>>>,
    initial_layout: DockAreaLayout,
    preset_layout: PresetLayout,
) -> impl IntoElement {
    let layout = signal(initial_layout);
    let layout_revision = signal(0_u64);
    let area = component_ref::<DockArea>();
    let command_state = state.clone();
    let command_area = area;
    let command_layout = layout;
    let command_revision = layout_revision;
    effect(move || {
        let commands = command_state.workspace_commands.get();
        if commands.is_empty() {
            return;
        }
        let Some(api) = command_area.api::<DockAreaApi>() else {
            return;
        };
        command_state.workspace_commands.set(Vec::new());
        for command in commands {
            if let WorkspaceCommand::ApplyPreset(preset) = command {
                command_layout.set(preset_layout(preset));
                command_revision.update(|revision| *revision += 1);
                command_state.split_editor.set(false);
                command_state.terminal_visible.set(preset >= 2);
                command_state.terminal_layout.set(if preset == 2 {
                    TerminalLayout::Half
                } else {
                    TerminalLayout::Side
                });
                command_state.focus_panel(SharedString::from("editor:primary"));
            } else {
                execute_command(&command_state, &api, command);
            }
        }
    });

    let appearance_state = state.clone();
    effect(move || {
        let _ = Storage::set_item(
            BLUR_STORAGE_KEY,
            appearance_state.glass_blur.get().to_string(),
        );
        let _ = Storage::set_item(
            ALPHA_STORAGE_KEY,
            appearance_state.glass_alpha.get().to_string(),
        );
        let _ = Storage::set_item(
            MESH_STORAGE_KEY,
            match appearance_state.mesh_preset.get() {
                MeshPreset::Mono => "mono",
                MeshPreset::Bruma => "bruma",
                MeshPreset::Puro => "puro",
            },
        );
        let _ = Storage::set_item(
            TOUCH_STORAGE_KEY,
            match appearance_state.touch_mode.get() {
                TouchMode::Auto => "auto",
                TouchMode::Touch => "touch",
            },
        );
        let _ = Storage::set_item(
            TERMINAL_VISIBLE_STORAGE_KEY,
            appearance_state.terminal_visible.get().to_string(),
        );
        let _ = Storage::set_item(
            TERMINAL_LAYOUT_STORAGE_KEY,
            match appearance_state.terminal_layout.get() {
                TerminalLayout::Side => "side",
                TerminalLayout::Half => "half",
                TerminalLayout::Full => "full",
            },
        );
        let _ = Storage::set_item(
            SPLIT_EDITOR_STORAGE_KEY,
            appearance_state.split_editor.get().to_string(),
        );
    });

    let tab_panels = panels.clone();
    let content_panels = panels.clone();
    let content_state = state.clone();
    let toolbar_area = area;
    let toolbar_state = state.clone();
    let active_state = state.clone();
    let remove_state = state.clone();
    let zoom_state = state.clone();
    let terminal_visible = state.terminal_visible;
    let split_editor = state.split_editor;
    let glass_alpha = state.glass_alpha;
    let glass_blur = state.glass_blur;

    view().flex_1().child(
        dock_area()
            .layout(move || {
                layout_revision.get();
                layout.get()
            })
            .panels(move || {
                let mut terminal = DockPanelOptions::new("terminal:main");
                terminal.visible = Some(terminal_visible.get());
                let mut secondary = DockPanelOptions::new("editor:secondary");
                secondary.visible = Some(split_editor.get());
                vec![terminal, secondary]
            })
            .group_class("rounded-lg border border-border overflow-hidden")
            .group_style(move |style| {
                style
                    .bg(tokens::glass().opacity(glass_alpha.get()))
                    .backdrop_blur(px(glass_blur.get()))
            })
            .tab_bar_class("flex-row h-10 border-b")
            .tab_bar_style(move |style| {
                style
                    .bg(tokens::glass_sub().opacity(glass_alpha.get()))
                    .border_color(tokens::border())
            })
            .content_class("bg-editor-bg")
            .dock_class("bg-glass")
            .handle_class("bg-border hover:bg-primary active:bg-primary")
            .handle_accessibility_label("Resize workspace panel")
            .render_tab(move |tab: &DockTab| {
                let title = tab_panels
                    .iter()
                    .find(|panel| panel.id() == tab.panel.as_str())
                    .map(|panel| panel.title())
                    .unwrap_or("Panel");
                let selected = tab.active;
                view()
                    .test_id(&format!("panel-tab-{}", tab.panel))
                    .h(px(40.0))
                    .px_3()
                    .flex_row()
                    .items_center()
                    .bg(move || {
                        if selected {
                            tokens::editor_bg()
                        } else {
                            tokens::sidebar()
                        }
                    })
                    .child(text(title).text_sm().text_color(move || {
                        if selected {
                            tokens::foreground()
                        } else {
                            tokens::muted_foreground()
                        }
                    }))
            })
            .render_toolbar(move |tab: &DockTab| {
                let panel = tab.panel.clone();
                let area = toolbar_area;
                let state = toolbar_state.clone();
                view().flex_1().flex_row().justify_end().child(icon_button(
                    X,
                    "Close panel",
                    || false,
                    move || {
                        if panel.as_str() == "terminal:main" {
                            state.terminal_visible.set(false);
                        } else if panel.as_str() == "editor:secondary" {
                            state.split_editor.set(false);
                            state.focus_panel(SharedString::from("editor:primary"));
                        } else if let Some(api) = area.api::<DockAreaApi>() {
                            api.close_panel(panel.clone());
                        }
                    },
                ))
            })
            .render_panel(move |panel: &DockPanel| {
                content_panels
                    .iter()
                    .find(|candidate| candidate.id() == panel.id.as_str())
                    .map(|candidate| candidate.render(&content_state))
                    .unwrap_or_else(|| empty_state("Panel not registered").into_element())
            })
            .render_empty(|_: &DockPlacement| empty_state("Empty dock").into_element())
            .render_drop_indicator(|_: &DockDropIndicator| {
                view().bg(|| tokens::primary()).opacity(0.28).size_full()
            })
            .on_layout_change(move |next: &DockAreaLayout| {
                let accepted = enforce_region_limit(next, &layout.get_untracked());
                layout.set(accepted.clone());
                layout_revision.update(|revision| *revision += 1);
                if let Ok(json) = layout_to_json(&accepted) {
                    let _ = Storage::set_item(WORKSPACE_STORAGE_KEY, json);
                }
            })
            .on_panel_active_change(move |event: &DockAreaEvent| {
                if let DockAreaEvent::PanelActiveChange(panel, true) = event {
                    active_state.focus_panel(SharedString::from(panel.to_string()));
                }
            })
            .on_panel_remove(move |panel: &PanelId| {
                if panel.as_str() == "terminal:main" {
                    remove_state.terminal_visible.set(false);
                } else if panel.as_str() == "editor:secondary" {
                    remove_state.split_editor.set(false);
                }
            })
            .on_zoom_change(move |panel: &Option<PanelId>| {
                if panel
                    .as_ref()
                    .is_some_and(|id| id.as_str() == "terminal:main")
                {
                    zoom_state.terminal_layout.set(TerminalLayout::Full);
                } else if zoom_state.terminal_layout.get() == TerminalLayout::Full {
                    zoom_state.terminal_layout.set(TerminalLayout::Side);
                }
            })
            .component_ref(&area)
            .size_full(),
    )
}

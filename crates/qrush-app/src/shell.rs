//! QRUSH shell: global chrome and one native dock workspace. Features are
//! resolved through `Panel`; their state does not depend on a fixed slot.

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use qrush_bridge::state::{TerminalLayout, WorkspaceCommand};
use qrush_bridge::workspace::{default_layout, layout_from_json, preset_layout};
use qrush_bridge::{Panel, Shared, UiState};

use crate::chrome::{ambient_background, title_bar};
use crate::workspace::{PresetLayout, WORKSPACE_STORAGE_KEY, restore_appearance, workspace_dock};

fn slot(panels: &[Box<dyn Panel>], id: &str, state: &Shared) -> AnyElement {
    panels
        .iter()
        .find(|panel| panel.id() == id)
        .map(|panel| panel.render(state))
        .unwrap_or_else(|| view().into_element())
}

fn register_shortcuts(state: &Shared) {
    for (key, preset) in [("mod+1", 1), ("mod+2", 2), ("mod+3", 3)] {
        let state = state.clone();
        on_key(key, move |_| {
            state.workspace_command(WorkspaceCommand::ApplyPreset(preset));
        });
    }
    let st = state.clone();
    on_key("mod+b", move |_| {
        st.open_panel(SharedString::from("explorer:main"))
    });
    let st = state.clone();
    on_key("mod+j", move |_| {
        if st.terminal_visible.get() {
            st.workspace_command(WorkspaceCommand::ClosePanel(SharedString::from(
                "terminal:main",
            )));
        } else {
            st.open_panel(SharedString::from("terminal:main"));
        }
    });
    let st = state.clone();
    on_key("mod+\\", move |_| {
        st.workspace_command(WorkspaceCommand::SetTerminalLayout(
            if st.terminal_layout.get() == TerminalLayout::Full {
                TerminalLayout::Half
            } else {
                TerminalLayout::Full
            },
        ));
    });
    let st = state.clone();
    on_key("mod+i", move |_| {
        st.open_panel(SharedString::from("assistant:main"))
    });
    let st = state.clone();
    on_key("mod+p", move |_| st.palette_open.set(true));
    let st = state.clone();
    on_key("mod+,", move |_| {
        st.open_panel(SharedString::from("settings:main"))
    });
    let st = state.clone();
    on_key("mod+enter", move |_| {
        st.workspace_command(WorkspaceCommand::ToggleSplitEditor);
    });
    let st = state.clone();
    on_key("shift+mod+s", move |_| {
        st.workspace_command(WorkspaceCommand::SwapEditors);
    });
}

pub fn ide_shell(state: UiState, panels: Vec<Box<dyn Panel>>) -> impl IntoElement {
    let state = state.shared();
    let panels = Rc::new(panels);
    restore_appearance(&state);
    register_shortcuts(&state);
    let initial_layout = Storage::get_item(WORKSPACE_STORAGE_KEY)
        .map(|json| layout_from_json(&json))
        .unwrap_or_else(default_layout);
    let presets: PresetLayout = Rc::new(preset_layout);

    view()
        .flex_1()
        .flex_col()
        .bg(|| qrush_ui::tokens::background())
        .text_color(|| qrush_ui::tokens::foreground())
        .child(ambient_background(&state))
        .child(title_bar(&state))
        .child(
            view()
                .flex_row()
                .flex_1()
                .child(slot(&panels, "activitybar", &state))
                .child(workspace_dock(
                    &state,
                    panels.clone(),
                    initial_layout,
                    presets,
                )),
        )
        .child(slot(&panels, "statusbar", &state))
        .child(slot(&panels, "palette", &state))
}

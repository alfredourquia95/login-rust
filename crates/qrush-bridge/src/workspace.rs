//! Pure workspace-layout model: presets, region limits and the NSH dock
//! persistence format. Signals, storage and view refs belong to the app.

use nsh_base::dock::{
    DockAreaLayout, DockAreaState, DockLayout, DockNode, DockPlacement, DockRegion, PanelId,
    PanelKeys,
};
use nsh_core::prelude::*;

pub const EXPLORER: &str = "explorer:main";
pub const GIT: &str = "git:main";
pub const SEARCH: &str = "search:main";
pub const APPEARANCE: &str = "appearance:main";
pub const EDITOR_PRIMARY: &str = "editor:primary";
pub const EDITOR_SECONDARY: &str = "editor:secondary";
pub const TERMINAL: &str = "terminal:main";
pub const ASSISTANT: &str = "assistant:main";
pub const SETTINGS: &str = "settings:main";
pub const UBUNTU: &str = "ubuntu:main";
pub const DEBUG: &str = "debug:main";

pub const KNOWN_PANELS: &[&str] = &[
    EXPLORER,
    GIT,
    SEARCH,
    APPEARANCE,
    EDITOR_PRIMARY,
    EDITOR_SECONDARY,
    TERMINAL,
    ASSISTANT,
    SETTINGS,
    UBUNTU,
    DEBUG,
];

fn tabs(panel: &'static str) -> DockLayout {
    DockLayout::tabs().panel(panel)
}

fn dock(panel: &'static str, size: f32) -> DockRegion {
    let mut region = DockRegion::new(tabs(panel));
    region.size = Some(px(size));
    region.open = Some(true);
    region.collapsible = Some(true);
    region
}

pub fn preset_layout(preset: u8) -> DockAreaLayout {
    match preset {
        1 => DockAreaLayout::new(DockLayout::h_split().child(tabs(EDITOR_PRIMARY), None))
            .normalized(),
        2 => DockAreaLayout::new(
            DockLayout::h_split()
                .child(tabs(EDITOR_PRIMARY), None)
                .child(tabs(TERMINAL), None),
        )
        .normalized(),
        _ => DockAreaLayout::new(tabs(EDITOR_PRIMARY))
            .with_dock(DockPlacement::Left, dock(EXPLORER, 208.0))
            .with_dock(DockPlacement::Right, dock(TERMINAL, 320.0))
            .normalized(),
    }
}

pub fn default_layout() -> DockAreaLayout {
    preset_layout(3)
}

pub fn split_editor_layout() -> DockAreaLayout {
    DockAreaLayout::new(
        DockLayout::h_split()
            .child(tabs(EDITOR_PRIMARY), None)
            .child(tabs(EDITOR_SECONDARY), None),
    )
    .normalized()
}

pub fn stacked_terminal_assistant_layout() -> DockAreaLayout {
    let right = DockRegion::new(
        DockLayout::v_split()
            .child(tabs(TERMINAL), None)
            .child(tabs(ASSISTANT), None),
    );
    DockAreaLayout::new(tabs(EDITOR_PRIMARY))
        .with_dock(DockPlacement::Left, dock(EXPLORER, 208.0))
        .with_dock(DockPlacement::Right, right)
        .normalized()
}

pub fn panel_ids(layout: &DockAreaLayout) -> Vec<PanelId> {
    let (center, docks) = layout.to_trees();
    let mut ids: Vec<PanelId> = center.panels().collect();
    ids.extend(
        docks
            .iter()
            .flat_map(|(_, tree, _)| tree.panels().collect::<Vec<_>>()),
    );
    ids
}

fn center_regions(node: &DockNode) -> usize {
    match node {
        DockNode::Split { children, .. } => children.iter().map(center_regions).sum(),
        DockNode::Tabs { panels, .. } => usize::from(!panels.is_empty()),
    }
}

fn node_has_panels(node: &DockNode) -> bool {
    match node {
        DockNode::Split { children, .. } => children.iter().any(node_has_panels),
        DockNode::Tabs { panels, .. } => !panels.is_empty(),
    }
}

/// Counts center tab groups individually and each open edge dock once.
pub fn visible_region_count(layout: &DockAreaLayout) -> usize {
    let mut count = center_regions(&layout.center);
    for region in [&layout.left, &layout.right, &layout.bottom]
        .into_iter()
        .flatten()
    {
        if region.open.unwrap_or(true) && node_has_panels(&region.layout) {
            count += 1;
        }
    }
    count
}

pub fn enforce_region_limit(
    candidate: &DockAreaLayout,
    previous: &DockAreaLayout,
) -> DockAreaLayout {
    if visible_region_count(candidate) <= 3 {
        return candidate.clone();
    }
    let mut without_explorer = candidate.clone();
    if let Some(left) = without_explorer.left.as_mut() {
        if left.open.unwrap_or(true) {
            left.open = Some(false);
            if visible_region_count(&without_explorer) <= 3 {
                return without_explorer.normalized();
            }
        }
    }
    previous.clone()
}

pub fn layout_to_json(layout: &DockAreaLayout) -> Result<String, serde_json::Error> {
    serde_json::to_string(&layout.to_state(&PanelKeys))
}

pub fn layout_from_json(json: &str) -> DockAreaLayout {
    let fallback = default_layout();
    let Ok(state) = serde_json::from_str::<DockAreaState>(json) else {
        return fallback;
    };
    let layout = DockAreaLayout::from_state(&state, &mut PanelKeys).normalized();
    if panel_ids(&layout)
        .iter()
        .all(|id| KNOWN_PANELS.contains(&id.as_str()))
    {
        layout
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node_shape(node: &DockNode) -> String {
        match node {
            DockNode::Split {
                axis,
                children,
                sizes,
                ..
            } => format!(
                "split({axis:?};{};{sizes:?})",
                children
                    .iter()
                    .map(node_shape)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            DockNode::Tabs {
                panels,
                active_index,
                ..
            } => format!("tabs({panels:?};{active_index})"),
        }
    }

    fn assert_same_shape(actual: &DockAreaLayout, expected: &DockAreaLayout) {
        assert_eq!(node_shape(&actual.center), node_shape(&expected.center));
        for placement in DockPlacement::DOCKS {
            let actual_dock = actual.dock(placement);
            let expected_dock = expected.dock(placement);
            assert_eq!(actual_dock.is_some(), expected_dock.is_some());
            if let (Some(actual), Some(expected)) = (actual_dock, expected_dock) {
                assert_eq!(node_shape(&actual.layout), node_shape(&expected.layout));
                assert_eq!(actual.size, expected.size);
                assert_eq!(actual.open, expected.open);
            }
        }
    }

    #[test]
    fn presets_have_expected_region_counts() {
        assert_eq!(visible_region_count(&preset_layout(1)), 1);
        assert_eq!(visible_region_count(&preset_layout(2)), 2);
        assert_eq!(visible_region_count(&preset_layout(3)), 3);
    }

    #[test]
    fn stacked_right_dock_counts_as_one_region() {
        let layout = stacked_terminal_assistant_layout();
        assert_eq!(visible_region_count(&layout), 3);
        assert!(panel_ids(&layout).contains(&PanelId::from(ASSISTANT)));
    }

    #[test]
    fn persistence_round_trip_preserves_layout() {
        let layout = stacked_terminal_assistant_layout();
        let json = layout_to_json(&layout).expect("serialize workspace");
        let restored = layout_from_json(&json);
        assert_same_shape(&restored, &layout.normalized());
    }

    #[test]
    fn invalid_or_unknown_layout_falls_back_safely() {
        assert_same_shape(&layout_from_json("not json"), &default_layout());
        let unknown = DockAreaLayout::new(tabs("removed:panel"));
        let json = layout_to_json(&unknown).expect("serialize unknown panel");
        assert_same_shape(&layout_from_json(&json), &default_layout());
    }

    #[test]
    fn fourth_region_closes_left_dock_first() {
        let candidate = split_editor_layout()
            .with_dock(DockPlacement::Left, dock(EXPLORER, 208.0))
            .with_dock(DockPlacement::Right, dock(TERMINAL, 320.0));
        assert_eq!(visible_region_count(&candidate), 4);
        let accepted = enforce_region_limit(&candidate, &preset_layout(1));
        assert_eq!(visible_region_count(&accepted), 3);
        assert_eq!(
            accepted.left.as_ref().and_then(|dock| dock.open),
            Some(false)
        );
    }

    #[test]
    fn excessive_layout_without_left_dock_is_rejected() {
        let candidate = split_editor_layout()
            .with_dock(DockPlacement::Right, dock(TERMINAL, 320.0))
            .with_dock(DockPlacement::Bottom, dock(ASSISTANT, 220.0));
        let previous = preset_layout(1);
        assert_eq!(enforce_region_limit(&candidate, &previous), previous);
    }
}

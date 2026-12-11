//! The panel registry: the single place that knows which features exist.
//!
//! To add a panel, implement `Panel` in its crate and push it here. The
//! shell reads this list by id; it never imports a concrete feature.

use qrush_bridge::panel::Panel;
use qrush_feature_activitybar::ActivityBarPanel;
use qrush_feature_appearance::AppearancePanel;
use qrush_feature_assistant::AssistantPanel;
use qrush_feature_debug::DebugPanel;
use qrush_feature_editor::{EditorPanel, SecondaryEditorPanel};
use qrush_feature_explorer::ExplorerPanel;
use qrush_feature_git::GitPanel;
use qrush_feature_palette::PalettePanel;
use qrush_feature_search::SearchPanel;
use qrush_feature_settings::SettingsPanel;
use qrush_feature_statusbar::StatusBarPanel;
use qrush_feature_terminal::TerminalPanel;
use qrush_feature_ubuntu::UbuntuPanel;

/// All panels the shell composes, in registration order (order does not
/// matter for layout: the shell places them by `id`).
pub fn panels() -> Vec<Box<dyn Panel>> {
    vec![
        Box::new(ActivityBarPanel),
        Box::new(ExplorerPanel),
        Box::new(EditorPanel),
        Box::new(SecondaryEditorPanel),
        Box::new(TerminalPanel),
        Box::new(AppearancePanel),
        Box::new(SettingsPanel),
        Box::new(DebugPanel),
        Box::new(SearchPanel),
        Box::new(GitPanel),
        Box::new(AssistantPanel),
        Box::new(UbuntuPanel),
        Box::new(StatusBarPanel),
        Box::new(PalettePanel),
    ]
}

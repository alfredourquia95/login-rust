//! The panel registry: the single place that knows which features exist.
//!
//! To add a panel, implement `Panel` in its crate and push it here. The
//! shell reads this list by id; it never imports a concrete feature.

use qrush_bridge::panel::Panel;
use qrush_feature_activitybar::ActivityBarPanel;
use qrush_feature_editor::EditorPanel;
use qrush_feature_explorer::ExplorerPanel;
use qrush_feature_palette::PalettePanel;
use qrush_feature_statusbar::StatusBarPanel;
use qrush_feature_terminal::TerminalPanel;

/// All panels the shell composes, in registration order (order does not
/// matter for layout: the shell places them by `id`).
pub fn panels() -> Vec<Box<dyn Panel>> {
    vec![
        Box::new(ActivityBarPanel),
        Box::new(ExplorerPanel),
        Box::new(EditorPanel),
        Box::new(TerminalPanel),
        Box::new(StatusBarPanel),
        Box::new(PalettePanel),
    ]
}

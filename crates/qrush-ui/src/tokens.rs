//! Semantic access to the QRUSH theme tokens (`theme.json`). All colors
//! go through here or through token classes — never raw values.

use nsh_base::theme;
use nsh_core::prelude::*;

pub const TOUCH_TARGET: f32 = 48.0;
pub const PANEL_HEADER: f32 = 40.0;
pub const TITLE_BAR: f32 = 56.0;
pub const RADIUS_PANEL: f32 = 12.0;
pub const DURATION_STATE_MS: u64 = 80;
pub const DURATION_OVERLAY_MS: u64 = 150;
pub const DURATION_LAYOUT_MS: u64 = 180;

pub fn background() -> AdaptiveColor {
    theme().background
}

pub fn foreground() -> AdaptiveColor {
    theme().foreground
}

pub fn muted_foreground() -> AdaptiveColor {
    theme().muted_foreground
}

pub fn border() -> AdaptiveColor {
    theme().border
}

pub fn sidebar() -> AdaptiveColor {
    theme()
        .color("sidebar")
        .unwrap_or_else(|| theme().background)
}

pub fn sidebar_border() -> AdaptiveColor {
    theme()
        .color("sidebar-border")
        .unwrap_or_else(|| theme().border)
}

pub fn accent() -> AdaptiveColor {
    theme().accent
}

pub fn accent_foreground() -> AdaptiveColor {
    theme().accent_foreground
}

pub fn primary() -> AdaptiveColor {
    theme().primary
}

pub fn primary_foreground() -> AdaptiveColor {
    theme().primary_foreground
}

pub fn secondary() -> AdaptiveColor {
    theme().secondary
}

pub fn tertiary() -> AdaptiveColor {
    theme().color("tertiary").unwrap_or_else(|| theme().accent)
}

pub fn warning() -> AdaptiveColor {
    theme().color("warning").unwrap_or_else(|| theme().primary)
}

pub fn success() -> AdaptiveColor {
    theme().color("success").unwrap_or_else(|| theme().primary)
}

pub fn glass() -> AdaptiveColor {
    theme().color("glass").unwrap_or_else(|| theme().card)
}

pub fn glass_sub() -> AdaptiveColor {
    theme().color("glass-sub").unwrap_or_else(|| theme().accent)
}

pub fn statusbar() -> AdaptiveColor {
    theme()
        .color("statusbar")
        .unwrap_or_else(|| theme().primary)
}

pub fn statusbar_foreground() -> AdaptiveColor {
    theme()
        .color("statusbar-foreground")
        .unwrap_or_else(|| theme().primary_foreground)
}

pub fn editor_bg() -> AdaptiveColor {
    theme()
        .color("editor-bg")
        .unwrap_or_else(|| theme().background)
}

pub fn git_modified() -> AdaptiveColor {
    theme()
        .color("git-modified")
        .unwrap_or_else(|| theme().foreground)
}

pub fn git_untracked() -> AdaptiveColor {
    theme()
        .color("git-untracked")
        .unwrap_or_else(|| theme().foreground)
}

#[allow(dead_code)]
pub fn git_ignored() -> AdaptiveColor {
    theme()
        .color("git-ignored")
        .unwrap_or_else(|| theme().muted_foreground)
}

//! Semantic access to the QRUSH theme tokens (`theme.json`). All colors
//! go through here or through token classes — never raw values.

use nsh_base::theme;
use nsh_core::prelude::*;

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
    theme().color("sidebar").unwrap_or_else(|| theme().background)
}

pub fn sidebar_border() -> AdaptiveColor {
    theme().color("sidebar-border").unwrap_or_else(|| theme().border)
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

pub fn statusbar() -> AdaptiveColor {
    theme().color("statusbar").unwrap_or_else(|| theme().primary)
}

pub fn statusbar_foreground() -> AdaptiveColor {
    theme().color("statusbar-foreground").unwrap_or_else(|| theme().primary_foreground)
}

pub fn editor_bg() -> AdaptiveColor {
    theme().color("editor-bg").unwrap_or_else(|| theme().background)
}

pub fn git_modified() -> AdaptiveColor {
    theme().color("git-modified").unwrap_or_else(|| theme().foreground)
}

pub fn git_untracked() -> AdaptiveColor {
    theme().color("git-untracked").unwrap_or_else(|| theme().foreground)
}

#[allow(dead_code)]
pub fn git_ignored() -> AdaptiveColor {
    theme().color("git-ignored").unwrap_or_else(|| theme().muted_foreground)
}

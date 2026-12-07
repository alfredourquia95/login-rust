//! Semantic access to the app's theme tokens. All colors in the app go
//! through here or through token classes, never raw values.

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

pub fn accent() -> AdaptiveColor {
    theme().accent
}

pub fn primary() -> AdaptiveColor {
    theme().primary
}

#[allow(dead_code)]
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

//! Drawn icons (Lucide-style SVG paths, stroke = currentColor). Never a
//! text character or emoji standing in for an icon.

use nsh_core::element::{ImageSrc, Svg};
use nsh_core::prelude::*;

fn lucide(paths: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" \
         fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" \
         stroke-linecap=\"round\" stroke-linejoin=\"round\">{paths}</svg>"
    )
}

/// A drawn icon, sized in points; color follows `text_color` (currentColor).
pub fn icon(paths: &str, size: f32) -> Svg {
    svg(ImageSrc::svg_markup(&lucide(paths)))
        .w(px(size))
        .h(px(size))
}

pub const FILES: &str = "<path d=\"M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z\"/><path d=\"M14 2v4a2 2 0 0 0 2 2h4\"/>";
pub const SEARCH: &str = "<circle cx=\"11\" cy=\"11\" r=\"8\"/><path d=\"m21 21-4.3-4.3\"/>";
pub const GIT_BRANCH: &str = "<line x1=\"6\" x2=\"6\" y1=\"3\" y2=\"15\"/><circle cx=\"18\" cy=\"6\" r=\"3\"/><circle cx=\"6\" cy=\"18\" r=\"3\"/><path d=\"M18 9a9 9 0 0 1-9 9\"/>";
pub const PLAY: &str = "<polygon points=\"6 3 20 12 6 21 6 3\"/>";
pub const TERMINAL: &str = "<polyline points=\"4 17 10 11 4 5\"/><line x1=\"12\" x2=\"20\" y1=\"19\" y2=\"19\"/>";
pub const COMMAND: &str = "<path d=\"M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3\"/>";
pub const X: &str = "<path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/>";
pub const ALERT_TRIANGLE: &str = "<path d=\"m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z\"/><path d=\"M12 9v4\"/><path d=\"M12 17h.01\"/>";
pub const X_CIRCLE: &str = "<circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"m15 9-6 6\"/><path d=\"m9 9 6 6\"/>";
pub const ZAP: &str = "<polygon points=\"13 2 3 14 12 14 11 22 21 10 12 10 13 2\"/>";
pub const CHEVRON_RIGHT: &str = "<path d=\"m9 18 6-6-6-6\"/>";

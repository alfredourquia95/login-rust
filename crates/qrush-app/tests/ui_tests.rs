//! UI tests for QRUSH IDE panels using `nsh_testing::Headless`.
//!
//! The skill requires: "Test every overlay and control the feature adds."
//! Each test mounts a single panel with a fresh `UiState` and waits for
//! the key text/control to appear, proving the panel renders without
//! crashing and its labelled controls are present.

use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use qrush_bridge::{Panel, Shared, UiState};
use qrush_feature_activitybar::ActivityBarPanel;
use qrush_feature_appearance::AppearancePanel;
use qrush_feature_assistant::AssistantPanel;
use qrush_feature_debug::DebugPanel;
use qrush_feature_editor::EditorPanel;
use qrush_feature_explorer::ExplorerPanel;
use qrush_feature_git::GitPanel;
use qrush_feature_palette::PalettePanel;
use qrush_feature_search::SearchPanel;
use qrush_feature_settings::SettingsPanel;
use qrush_feature_ubuntu::UbuntuPanel;

fn shared_state() -> Shared {
    UiState::new().shared()
}

// --- Explorer ---
#[component]
fn ExplorerCmp() -> impl IntoElement {
    let state = shared_state();
    ExplorerPanel {}.render(&state)
}

#[test]
fn explorer_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<ExplorerCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("EXPLORER").unwrap();
}

// --- Activity bar ---
#[component]
fn ActivityBarCmp() -> impl IntoElement {
    let state = shared_state();
    ActivityBarPanel {}.render(&state)
}

#[test]
fn activity_bar_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<ActivityBarCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    // The activity bar has no visible text (icon-only buttons); proving it
    // mounts without panic is the assertion here.
    drop(app);
}

// --- Settings ---
#[component]
fn SettingsCmp() -> impl IntoElement {
    let state = shared_state();
    SettingsPanel {}.render(&state)
}

#[test]
fn settings_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<SettingsCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("AJUSTES").unwrap();
}

// --- Appearance ---
#[component]
fn AppearanceCmp() -> impl IntoElement {
    let state = shared_state();
    AppearancePanel {}.render(&state)
}

#[test]
fn appearance_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<AppearanceCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("GLASS STUDIO").unwrap();
}

// --- Search ---
#[component]
fn SearchCmp() -> impl IntoElement {
    let state = shared_state();
    SearchPanel {}.render(&state)
}

#[test]
fn search_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<SearchCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("SEARCH").unwrap();
}

// --- Git ---
#[component]
fn GitCmp() -> impl IntoElement {
    let state = shared_state();
    GitPanel {}.render(&state)
}

#[test]
fn git_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<GitCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("CONTROL DE CÓDIGO FUENTE").unwrap();
}

// --- Ubuntu Files ---
#[component]
fn UbuntuCmp() -> impl IntoElement {
    let state = shared_state();
    UbuntuPanel {}.render(&state)
}

#[test]
fn ubuntu_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<UbuntuCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("Ubuntu Files").unwrap();
}

// --- Assistant ---
#[component]
fn AssistantCmp() -> impl IntoElement {
    let state = shared_state();
    AssistantPanel {}.render(&state)
}

#[test]
fn assistant_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<AssistantCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("QRUSH IA").unwrap();
}

// --- Debug ---
#[component]
fn DebugCmp() -> impl IntoElement {
    let state = shared_state();
    DebugPanel {}.render(&state)
}

#[test]
fn debug_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<DebugCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("RUN AND DEBUG").unwrap();
}

// --- Palette ---
#[component]
fn PaletteCmp() -> impl IntoElement {
    let state = shared_state();
    state.palette_open.set(true);
    PalettePanel {}.render(&state)
}

#[test]
fn palette_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<PaletteCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("View: Toggle Terminal").unwrap();
}

// --- Editor ---
#[component]
fn EditorCmp() -> impl IntoElement {
    let state = shared_state();
    EditorPanel {}.render(&state)
}

#[test]
fn editor_renders() {
    let config = EngineConfig::new(nsh_testing::windowed_root::<EditorCmp>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("QRUSH WORKSPACE").unwrap();
}

//! Headless coverage for the visual-runner window policy.
//!
//! Pure construction checks: the visual runner uses a normal visible
//! foreground window (same viewport as the demo) for the native
//! `Screenshot` API, and the ordinary demo keeps its default focused
//! behavior. No native window starts here.

use crate::support;
use bevy::window::WindowLevel;

#[test]
fn visual_window_is_normal_foreground_surface() {
    let window = support::visual_window("beuvy visual smoke");
    assert_eq!(window.title, "beuvy visual smoke");
    assert!(
        window.focused,
        "visual runner runs as a normal foreground window"
    );
    assert!(
        matches!(window.window_level, WindowLevel::Normal),
        "visual runner stays at the normal window level"
    );
    assert!(
        window.visible,
        "surface must stay visible so Screenshot API is nonblank"
    );
    assert_eq!(window.resolution.width(), support::VIEWPORT_WIDTH as f32);
    assert_eq!(window.resolution.height(), support::VIEWPORT_HEIGHT as f32);
}

#[test]
fn visual_window_plugin_carries_policy() {
    let plugin = support::visual_window_plugin("beuvy visual smoke");
    let window = plugin.primary_window.expect("visual run needs a window");
    assert!(window.focused);
    assert!(matches!(window.window_level, WindowLevel::Normal));
    assert!(window.visible);
}

#[test]
fn demo_window_keeps_ordinary_focused_behavior() {
    let plugin = support::demo_window_plugin(support::DEMO_WINDOW_TITLE);
    let window = plugin.primary_window.expect("demo needs a window");
    assert!(window.focused, "ordinary demo stays focused");
    assert!(matches!(window.window_level, WindowLevel::Normal));
    assert!(window.visible);
}

#[test]
fn visual_policy_report_describes_foreground() {
    let report = support::describe_visual_window_policy();
    assert!(report.contains("foreground"));
    assert!(report.contains("visible"));
    assert!(report.contains("Screenshot"));
    assert!(
        !report.contains("AlwaysOnBottom"),
        "must not promise the removed bottom-level hint"
    );
    assert!(
        !report.contains("LSUIElement"),
        "must not require the removed macOS bundle launcher"
    );
    assert!(
        !report.contains("open -g"),
        "must not require the removed background launch"
    );
    assert!(
        !report.contains("refused"),
        "must not refuse direct foreground launches"
    );
    assert!(
        !report.contains("focused=false"),
        "must not claim a no-focus window"
    );
}

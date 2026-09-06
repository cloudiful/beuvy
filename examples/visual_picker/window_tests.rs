//! Headless coverage for the visual-runner window policy.
//!
//! Pure construction checks: the visual runner requests a visible surface
//! that prefers to stay out of the way (`focused: false`,
//! `AlwaysOnBottom`, `visible: true`), the ordinary demo keeps its default
//! focused behavior, the policy report discloses platform limits (no
//! universal macOS guarantee; macOS needs the bundled `LSUIElement` app via
//! `open -g` and refuses raw launches), and the bundled-launch detector
//! used by that refusal is covered. No native window starts here.

use crate::support;
use bevy::window::WindowLevel;

#[test]
fn visual_window_requests_nonactivating_visible_surface() {
    let window = support::visual_window("beuvy visual smoke");
    assert_eq!(window.title, "beuvy visual smoke");
    assert!(!window.focused, "visual runner must not request focus");
    assert!(
        matches!(window.window_level, WindowLevel::AlwaysOnBottom),
        "visual runner stays below the current desktop window"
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
    assert!(!window.focused);
    assert!(matches!(window.window_level, WindowLevel::AlwaysOnBottom));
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
fn visual_policy_report_states_platform_limits() {
    let report = support::describe_visual_window_policy();
    assert!(report.contains("focused=false"));
    assert!(report.contains("AlwaysOnBottom"));
    assert!(report.contains("visible=true"));
    assert!(report.contains("Screenshot"));
    assert!(
        report.contains("X11") && report.contains("Wayland"),
        "must disclose where non-activation cannot be honored"
    );
    assert!(
        report.contains("LSUIElement") && report.contains("open -g"),
        "must document the bundled macOS launcher requirement"
    );
    assert!(
        report.contains("refused"),
        "must disclose that raw macOS launches are refused"
    );
    assert!(
        !report.contains("honored on macOS"),
        "must not claim a universal macOS non-activation guarantee"
    );
}

#[test]
fn bundled_launch_detector_accepts_only_app_bundle_paths() {
    use std::path::Path;
    assert!(crate::is_bundled_app_launch(Path::new(
        "/repo/target/visual-smoke/_bundle/BeuvyVisualPicker.app/Contents/MacOS/visual_picker"
    )));
    for raw in [
        "/repo/target/debug/examples/visual_picker",
        "/repo/target/debug/deps/visual_picker-abc123",
        "/repo/BeuvyVisualPicker.app/Contents/visual_picker",
        "/repo/BeuvyVisualPicker.app/visual_picker",
        "",
    ] {
        assert!(
            !crate::is_bundled_app_launch(Path::new(raw)),
            "raw path must not count as bundled: '{raw}'"
        );
    }
}

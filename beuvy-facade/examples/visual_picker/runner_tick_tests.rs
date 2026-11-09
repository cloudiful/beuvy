//! Headless tick coverage for the visual capture runner.
//!
//! Extracted from [`crate::runner`] to keep `runner.rs` under the line cap.
//! Exercises the real driver/message path without claiming native execution.

use crate::runner::{CAPTURE_GRACE_FRAMES, VisualFrames, tick_visual_capture};
use crate::{capture, driver, runner};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};
use std::path::PathBuf;

fn unique_dir(tag: &str) -> PathBuf {
    let id = std::process::id();
    PathBuf::from(capture::ARTIFACT_ROOT).join(format!("test-{tag}-{id}"))
}

fn test_config(tag: &str, settle: u64) -> runner::VisualConfig {
    let dir = unique_dir(tag);
    capture::prepare_current_dir(&dir).expect("prepare");
    runner::VisualConfig {
        screenshot_path: capture::screenshot_path(&dir, "initial"),
        manifest_path: capture::manifest_path(&dir),
        scenario: "initial".to_string(),
        artifact_dir: dir,
        settle_frames: settle,
        keep_artifacts: false,
    }
}

#[test]
fn tick_driver_error_fails_fast_with_exit() {
    let config = test_config("tick-error", 2);
    let dir = config.artifact_dir.clone();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(config.clone());
    app.insert_resource(VisualFrames::default());
    app.insert_resource({
        let mut driver = driver::SemanticDriver::new(driver::Scenario::Initial);
        driver.error = Some("boom missing".to_string());
        driver
    });
    app.add_systems(Update, tick_visual_capture);
    app.update();
    assert!(app.world().resource::<VisualFrames>().done);
    let text = std::fs::read_to_string(&config.manifest_path).expect("manifest");
    assert!(text.contains("boom missing"));
    let exits = app.world().resource::<Messages<AppExit>>();
    assert!(exits.iter_current_update_messages().any(|e| e.is_error()));
    assert!(dir.exists(), "fail preserves");
    capture::cleanup_on_success(&dir).expect("cleanup");
}

#[test]
fn tick_requests_screenshot_then_times_out_bounded() {
    let config = test_config("tick-timeout", 2);
    let dir = config.artifact_dir.clone();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(config.clone());
    app.insert_resource(VisualFrames::default());
    app.insert_resource({
        let mut driver = driver::SemanticDriver::new(driver::Scenario::Initial);
        driver.ready = true;
        driver.driven = true;
        driver
    });
    app.add_systems(Update, tick_visual_capture);
    for _ in 0..80 {
        app.update();
        if app.world().resource::<VisualFrames>().requested {
            break;
        }
    }
    assert!(app.world().resource::<VisualFrames>().requested);
    let count = app
        .world_mut()
        .query::<&Screenshot>()
        .iter(app.world())
        .count();
    assert_eq!(count, 1);
    // No duplicate async writer: exactly one entity observer (the
    // synchronous `on_visual_screenshot`) must watch the capture.
    let key = app
        .world()
        .event_key::<ScreenshotCaptured>()
        .expect("screenshot event key");
    let cached = app
        .world()
        .observers()
        .try_get_observers(key)
        .expect("screenshot observers");
    let entity_handlers: usize = cached
        .entity_observers()
        .values()
        .map(|map| map.len())
        .sum();
    assert_eq!(
        entity_handlers, 1,
        "tick must attach exactly one ScreenshotCaptured handler"
    );
    let grace = CAPTURE_GRACE_FRAMES as usize + 5;
    for _ in 0..grace {
        app.update();
    }
    assert!(app.world().resource::<VisualFrames>().done);
    let text = std::fs::read_to_string(&config.manifest_path).expect("manifest");
    assert!(text.contains("timed out waiting for screenshot"));
    let exits = app.world().resource::<Messages<AppExit>>();
    assert!(exits.iter_current_update_messages().any(|e| e.is_error()));
    assert!(dir.exists());
    capture::cleanup_on_success(&dir).expect("cleanup");
}

fn sized_image(pixels: Vec<u8>, format: TextureFormat) -> Image {
    Image::new(
        Extent3d {
            width: 8,
            height: 4,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        format,
        RenderAssetUsages::default(),
    )
}

#[test]
fn blank_guard_rejects_zero_and_transparent_buffers_only() {
    // Explicitly zero-filled nonempty capture: must fail, never PASS.
    let zeros = sized_image(vec![0u8; 8 * 4 * 4], TextureFormat::Rgba8UnormSrgb);
    assert!(runner::screenshot_image_blank(&zeros));
    // Fully transparent with nonzero RGB still presents as blank.
    let ghost = sized_image(
        [200u8, 180, 160, 0].repeat(8 * 4),
        TextureFormat::Rgba8UnormSrgb,
    );
    assert!(runner::screenshot_image_blank(&ghost));
    // Legitimate light UI (bright surface, dark text) must pass.
    let mut ui = vec![242u8; 8 * 4 * 4];
    ui[0] = 20;
    ui[1] = 24;
    ui[2] = 30;
    let light = sized_image(ui, TextureFormat::Rgba8UnormSrgb);
    assert!(!runner::screenshot_image_blank(&light));
}

#[test]
fn blank_screenshot_fails_and_preserves_artifacts() {
    let config = test_config("blank-guard", 2);
    let dir = config.artifact_dir.clone();
    let image = sized_image(vec![0u8; 8 * 4 * 4], TextureFormat::Rgba8UnormSrgb);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(config.clone());
    app.insert_resource(VisualFrames::default());
    app.add_observer(runner::on_visual_screenshot);
    let entity = app.world_mut().spawn_empty().id();
    app.world_mut()
        .trigger(ScreenshotCaptured { entity, image });
    assert!(app.world().resource::<VisualFrames>().done);
    let text = std::fs::read_to_string(&config.manifest_path).expect("manifest");
    assert!(text.contains("\"status\": \"fail\""));
    assert!(text.contains("blank"), "reason must name the blank capture");
    assert!(dir.exists(), "blank capture preserves artifacts");
    let exits = app.world().resource::<Messages<AppExit>>();
    assert!(exits.iter_current_update_messages().any(|e| e.is_error()));
    capture::cleanup_on_success(&dir).expect("cleanup");
}

#[test]
fn keep_artifacts_retains_success_screenshot_and_manifest() {
    let mut config = test_config("keep-artifacts", 2);
    config.keep_artifacts = true;
    let dir = config.artifact_dir.clone();
    let image = sized_image(vec![242u8; 8 * 4 * 4], TextureFormat::Rgba8UnormSrgb);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(config.clone());
    app.insert_resource(VisualFrames::default());
    app.add_observer(runner::on_visual_screenshot);
    let entity = app.world_mut().spawn_empty().id();
    app.world_mut()
        .trigger(ScreenshotCaptured { entity, image });
    assert!(app.world().resource::<VisualFrames>().done);
    assert!(dir.exists(), "keep-artifacts retains the pass directory");
    assert!(
        config.screenshot_path.exists(),
        "successful screenshot is retained"
    );
    let text = std::fs::read_to_string(&config.manifest_path).expect("manifest");
    assert!(text.contains("\"status\": \"pass\""));
    let exits = app.world().resource::<Messages<AppExit>>();
    assert!(exits.iter_current_update_messages().any(|e| e.is_success()));
    capture::cleanup_on_success(&dir).expect("cleanup");
}

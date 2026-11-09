//! Capture runner for the visual smoke example.
//!
//! Owns [`VisualConfig`]/[`VisualFrames`], the bounded capture tick, and the
//! native screenshot observer. Manifest bounds come from
//! [`crate::picker_records`]; artifacts use [`crate::capture`]; driving uses
//! [`crate::driver`]. Native windowing stays in `main`; headless tick tests
//! live in [`crate::runner_tick_tests`] without claiming native execution.

use crate::capture;
use crate::driver;
use crate::manifest;
use crate::picker_records;
use crate::scenarios;
use beuvy_components::picker::{DatePickerDayButton, DatePickerGrid};
use beuvy_components::{DatePicker, TimePicker};
use beuvy_runtime::button::Button;
use beuvy_runtime::button::DisabledButton;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::ui::UiScale;
use bevy::window::PrimaryWindow;
use std::path::{Path, PathBuf};

/// Fixed settle default shared with CLI parsing.
pub const DEFAULT_SETTLE_FRAMES: u64 = 120;
/// Grace after requesting a screenshot before timing out.
pub const CAPTURE_GRACE_FRAMES: u64 = 300;

/// Run configuration derived from CLI args.
#[derive(Resource, Clone)]
pub struct VisualConfig {
    /// Canonical scenario name (`as_str` output).
    pub scenario: String,
    /// Safe artifact directory inside `target/visual-smoke`.
    pub artifact_dir: PathBuf,
    /// Screenshot file for the scenario.
    pub screenshot_path: PathBuf,
    /// Manifest file for the run.
    pub manifest_path: PathBuf,
    /// Frames to settle before capturing.
    pub settle_frames: u64,
    /// Keep the screenshot and manifest after a successful run.
    pub keep_artifacts: bool,
}

/// Capture progress; keeps the runner bounded and auto-exiting.
#[derive(Resource, Default)]
pub struct VisualFrames {
    /// Frames elapsed in `Update`.
    pub count: u64,
    /// Screenshot requested.
    pub requested: bool,
    /// Terminal state reached.
    pub done: bool,
}

fn viewport(
    windows: &Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<&UiScale>,
    image: Option<[u32; 2]>,
) -> ([u32; 2], [u32; 2], Option<f32>, Option<f32>) {
    manifest::viewport_snapshot(
        windows,
        ui_scale,
        image,
        [
            crate::support::VIEWPORT_WIDTH,
            crate::support::VIEWPORT_HEIGHT,
        ],
    )
}

fn fail_and_exit(
    config: &VisualConfig,
    frames: &mut VisualFrames,
    exit: &mut MessageWriter<AppExit>,
    viewport: ([u32; 2], [u32; 2], Option<f32>, Option<f32>),
    label: &str,
    message: String,
) {
    frames.done = true;
    let rich = manifest::fail_manifest(
        &config.scenario,
        viewport,
        file_name(&config.screenshot_path),
        format!(
            "{message}; {}",
            capture::describe_paths(
                &config.artifact_dir,
                &config.screenshot_path,
                &config.manifest_path
            )
        ),
    );
    let _ = manifest::write_rich_manifest(&config.artifact_dir, &rich);
    eprintln!("visual-smoke FAIL {label} {}", rich.to_json());
    exit.write(AppExit::error());
}

/// Bounded capture tick: waits for the semantic driver, requests one native
/// screenshot, and fails with an artifact-preserving manifest on timeout.
#[allow(clippy::too_many_arguments)]
pub fn tick_visual_capture(
    mut commands: Commands,
    config: Res<VisualConfig>,
    mut frames: ResMut<VisualFrames>,
    driver: Res<driver::SemanticDriver>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    mut exit: MessageWriter<AppExit>,
) {
    if frames.done {
        return;
    }
    frames.count += 1;
    if let Some(error) = driver.error.as_deref() {
        let viewport = viewport(&windows, ui_scale.as_deref(), None);
        fail_and_exit(
            &config,
            &mut frames,
            &mut exit,
            viewport,
            "driver",
            format!("semantic driver failed: {error}"),
        );
        return;
    }
    if !driver.driven {
        if frames.count >= driver::MAX_WAIT_FRAMES + driver::POST_DRIVE_SETTLE_FRAMES + 120 {
            let viewport = viewport(&windows, ui_scale.as_deref(), None);
            fail_and_exit(
                &config,
                &mut frames,
                &mut exit,
                viewport,
                "wait",
                format!(
                    "timed out waiting for semantic driver (ready={})",
                    driver.ready
                ),
            );
        }
        return;
    }
    let target = config
        .settle_frames
        .max(driver.drive_frame + driver::POST_DRIVE_SETTLE_FRAMES);
    if !frames.requested && frames.count >= target {
        frames.requested = true;
        eprintln!(
            "visual-smoke capturing frame={} screenshot={}",
            frames.count,
            config.screenshot_path.display()
        );
        // Single synchronous writer: `on_visual_screenshot` persists the
        // image inline before the success cleanup removes the directory.
        // Do not re-add `save_to_disk` here; its second write races the
        // cleanup and fails with `No such file or directory` after PASS.
        commands
            .spawn(Screenshot::primary_window())
            .observe(on_visual_screenshot);
        return;
    }
    if frames.requested && frames.count >= target + CAPTURE_GRACE_FRAMES {
        let viewport = viewport(&windows, ui_scale.as_deref(), None);
        fail_and_exit(
            &config,
            &mut frames,
            &mut exit,
            viewport,
            "timeout",
            "timed out waiting for screenshot".to_string(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn on_visual_screenshot(
    shot: On<ScreenshotCaptured>,
    config: Res<VisualConfig>,
    mut frames: ResMut<VisualFrames>,
    mut exit: MessageWriter<AppExit>,
    date_pickers: Query<(Entity, &DatePicker)>,
    time_pickers: Query<(Entity, &TimePicker)>,
    buttons: Query<&Button>,
    date_grids: Query<(Entity, &DatePickerGrid)>,
    date_days: Query<(Entity, &DatePickerDayButton)>,
    layouts: Query<(&ComputedNode, &UiGlobalTransform)>,
    roots: Query<(Entity, &ComputedNode, &UiGlobalTransform), (With<Node>, Without<ChildOf>)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    disabled: Query<Has<DisabledButton>>,
    scrolls: Query<&ScrollPosition>,
) {
    if frames.done {
        return;
    }
    frames.done = true;
    let image = &shot.image;
    let (width, height) = (image.width(), image.height());
    let data_ok = image.data.as_ref().is_some_and(|data| !data.is_empty());
    if !config.screenshot_path.exists()
        && let Ok(dynamic) = image.clone().try_into_dynamic()
    {
        let _ = dynamic.to_rgb8().save(&config.screenshot_path);
    }
    let file_bytes = std::fs::metadata(&config.screenshot_path)
        .map(|meta| meta.len())
        .unwrap_or(0);
    let budget = capture::enforce_budget(&config.artifact_dir, capture::MAX_ARTIFACT_BYTES)
        .err()
        .map(|e| e.to_string());
    let (status, reason) = if width == 0 || height == 0 || !data_ok {
        (
            "fail",
            format!("empty screenshot {width}x{height}, data_ok={data_ok}"),
        )
    } else if file_bytes == 0 {
        ("fail", "screenshot file is missing or empty".to_string())
    } else if screenshot_image_blank(image) {
        (
            "fail",
            "screenshot pixels are blank (all zero or fully transparent); no presented frame captured".to_string(),
        )
    } else if let Some(budget) = budget {
        ("fail", budget)
    } else {
        (
            "pass",
            format!("captured {width}x{height}, file {file_bytes} bytes"),
        )
    };
    let viewport = viewport(&windows, ui_scale.as_deref(), Some([width, height]));
    let (entities, date_cells) = picker_records::collect_picker_records(
        &date_pickers,
        &time_pickers,
        &buttons,
        &date_grids,
        &date_days,
        &layouts,
        &roots,
    );
    let state = scenario_snapshot(&date_pickers, &time_pickers, &disabled, &scrolls);
    // Screenshot-only unit worlds carry no picker tree; native runs always
    // do because the driver gates capture on readiness.
    let has_tree = entities
        .iter()
        .any(|e| e.found && (e.key == "date_root" || e.key == "time_root"));
    let scenario_err = if !has_tree {
        None
    } else {
        scenarios::verify_run(
            &config.scenario,
            &entities,
            &date_cells,
            viewport.0,
            viewport.1,
            viewport.2,
            viewport.3,
            &state,
        )
        .err()
    };
    let (status, reason) = if status == "fail" {
        (status, reason)
    } else if let Some(err) = scenario_err {
        ("fail", format!("scenario check: {err}"))
    } else {
        (status, reason)
    };
    let rich = manifest::RichManifest {
        scenario: config.scenario.clone(),
        viewport_logical: viewport.0,
        viewport_physical: viewport.1,
        window_scale_factor: viewport.2,
        ui_scale: viewport.3,
        image_size: [width, height],
        screenshot_file: file_name(&config.screenshot_path),
        status: status.to_string(),
        message: format!(
            "{reason}; {}",
            capture::describe_paths(
                &config.artifact_dir,
                &config.screenshot_path,
                &config.manifest_path
            )
        ),
        entities,
        date_cells,
    };
    let wrote = manifest::write_rich_manifest(&config.artifact_dir, &rich);
    if status == "pass" && wrote.is_ok() {
        eprintln!("visual-smoke PASS {}", rich.to_json());
        if config.keep_artifacts {
            eprintln!("visual-smoke retained {}", config.artifact_dir.display());
        } else if let Err(e) = capture::cleanup_on_success(&config.artifact_dir) {
            eprintln!(
                "visual-smoke warning: cleanup {} failed: {e}",
                config.artifact_dir.display()
            );
        } else {
            eprintln!("visual-smoke cleaned {}", config.artifact_dir.display());
        }
        exit.write(AppExit::Success);
    } else {
        eprintln!("visual-smoke FAIL {}", rich.to_json());
        exit.write(AppExit::error());
    }
}

/// Rejects blank captures before they can report PASS.
///
/// A fully occluded or never-presented window yields an all-zero (or fully
/// transparent) pixel buffer; without this guard the run writes a black PNG
/// yet reports PASS because dimensions and file size look healthy. Only
/// all-zero and fully-transparent buffers fail here: the legitimate light
/// UI (bright surface, dark text) always carries nonzero opaque pixels.
pub fn screenshot_image_blank(image: &Image) -> bool {
    let Some(data) = image.data.as_ref() else {
        return false;
    };
    if data.is_empty() {
        return false;
    }
    if data.iter().all(|byte| *byte == 0) {
        return true;
    }
    alpha_channel_blank(image.texture_descriptor.format, data)
}

/// True when every alpha byte is zero for 8-bit RGBA/BGRA captures.
///
/// Nonzero RGB with zero alpha still presents as blank, so it fails the
/// same way as an all-zero buffer. Unknown formats return false rather
/// than guessing a pixel layout.
fn alpha_channel_blank(format: TextureFormat, data: &[u8]) -> bool {
    if !matches!(
        format,
        TextureFormat::Rgba8Unorm
            | TextureFormat::Rgba8UnormSrgb
            | TextureFormat::Rgba8Snorm
            | TextureFormat::Rgba8Uint
            | TextureFormat::Rgba8Sint
            | TextureFormat::Bgra8Unorm
            | TextureFormat::Bgra8UnormSrgb
    ) {
        return false;
    }
    if data.len() % 4 != 0 {
        return false;
    }
    data.chunks_exact(4).all(|pixel| pixel[3] == 0)
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("screenshot.png")
        .to_string()
}

fn scenario_snapshot(
    date_pickers: &Query<(Entity, &DatePicker)>,
    time_pickers: &Query<(Entity, &TimePicker)>,
    disabled: &Query<Has<DisabledButton>>,
    scrolls: &Query<&ScrollPosition>,
) -> scenarios::ScenarioState {
    let date = date_pickers
        .iter()
        .find(|(_, p)| p.name == driver::DATE_PICKER_NAME)
        .map(|(_, p)| p.clone());
    let time = time_pickers
        .iter()
        .find(|(_, p)| p.name == driver::TIME_PICKER_NAME)
        .map(|(_, p)| p.clone());
    let dis = date_pickers
        .iter()
        .find(|(_, p)| p.name == driver::DISABLED_PICKER_NAME)
        .map(|(_, p)| p.clone());
    scenarios::ScenarioState {
        date_open: date.as_ref().is_some_and(|p| p.open),
        time_open: time.as_ref().is_some_and(|p| p.open),
        disabled_open: dis.as_ref().is_some_and(|p| p.open),
        disabled_trigger: dis
            .as_ref()
            .is_some_and(|p| disabled.get(p.trigger).unwrap_or(false)),
        date_changed: date
            .as_ref()
            .is_some_and(|p| p.value.to_iso() != "2024-05-06"),
        time_changed: time.as_ref().is_some_and(|p| p.value.to_iso() != "09:30"),
        scrolled: scrolls.iter().any(|pos| pos.0.y.abs() > 0.5),
    }
}

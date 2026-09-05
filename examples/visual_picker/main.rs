//! Visual smoke runner (foundation): real demo page, fixed viewport,
//! one native screenshot via `Screenshot::primary_window`, manifest, auto-exit.

#[path = "../support/mod.rs"]
mod support;

mod capture;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use std::path::{Path, PathBuf};

const SCENARIO_INITIAL: &str = "initial";
const DEFAULT_SETTLE_FRAMES: u64 = 120;
const CAPTURE_GRACE_FRAMES: u64 = 300;
const VISUAL_WINDOW_TITLE: &str = "beuvy visual smoke";

#[derive(Resource, Clone)]
struct VisualConfig {
    scenario: String,
    artifact_dir: PathBuf,
    screenshot_path: PathBuf,
    manifest_path: PathBuf,
    settle_frames: u64,
}

#[derive(Resource, Default)]
struct VisualFrames {
    count: u64,
    requested: bool,
    done: bool,
}

fn main() {
    if let Err(message) = run() {
        eprintln!("visual-smoke failed: {message}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let config = parse_args()?;
    capture::prepare_current_dir(&config.artifact_dir)
        .map_err(|e| format!("cannot prepare {}: {e}", config.artifact_dir.display()))?;
    eprintln!(
        "visual-smoke start scenario={} settle={} {}",
        config.scenario,
        config.settle_frames,
        capture::describe_paths(&config.artifact_dir, &config.screenshot_path, &config.manifest_path)
    );
    eprintln!(
        "visual-smoke page bytes={} viewport={}x{}",
        support::page_source().len(),
        support::VIEWPORT_WIDTH,
        support::VIEWPORT_HEIGHT
    );
    support::install_demo_action_resolver();
    let mut app = App::new();
    support::configure_demo_app(&mut app, VISUAL_WINDOW_TITLE);
    app.insert_resource(config.clone())
        .insert_resource(VisualFrames::default())
        .add_systems(Update, tick_visual_capture);
    app.run();
    Ok(())
}

fn parse_args() -> Result<VisualConfig, String> {
    let mut scenario = SCENARIO_INITIAL.to_string();
    let mut artifact_raw: Option<String> = None;
    let mut settle_frames = DEFAULT_SETTLE_FRAMES;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) => (k.to_string(), Some(v.to_string())),
            None => (arg.clone(), None),
        };
        match key.as_str() {
            "--help" | "-h" => {
                return Err(format!(
                    "usage: visual_picker [--scenario {SCENARIO_INITIAL}] [--artifact-dir target/visual-smoke/<name>] [--settle-frames N] (default {})",
                    capture::DEFAULT_CURRENT_DIR
                ));
            }
            "--scenario" => {
                scenario = inline.or_else(|| args.next()).ok_or("--scenario needs a value")?;
            }
            "--artifact-dir" => {
                let v = inline.or_else(|| args.next()).ok_or(
                    "--artifact-dir needs a value inside target/visual-smoke (default target/visual-smoke/current)",
                )?;
                if artifact_raw.is_some() {
                    return Err("duplicate --artifact-dir".to_string());
                }
                artifact_raw = Some(v);
            }
            "--settle-frames" => {
                let v = inline
                    .or_else(|| args.next())
                    .ok_or("--settle-frames needs a value")?;
                settle_frames = parse_settle(&v)?;
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if scenario != SCENARIO_INITIAL {
        return Err(format!(
            "unsupported scenario '{scenario}'; foundation supports only '{SCENARIO_INITIAL}'"
        ));
    }
    let artifact_dir = capture::resolve_artifact_dir(artifact_raw.as_deref())?;
    Ok(VisualConfig {
        screenshot_path: capture::screenshot_path(&artifact_dir, &scenario),
        manifest_path: capture::manifest_path(&artifact_dir),
        scenario,
        artifact_dir,
        settle_frames,
    })
}

fn parse_settle(value: &str) -> Result<u64, String> {
    let frames = value
        .parse::<u64>()
        .map_err(|_| "--settle-frames must be a positive integer")?;
    if frames == 0 || frames > 10_000 {
        return Err("--settle-frames must be in 1..=10000".to_string());
    }
    Ok(frames)
}

fn tick_visual_capture(
    mut commands: Commands,
    config: Res<VisualConfig>,
    mut frames: ResMut<VisualFrames>,
    mut exit: MessageWriter<AppExit>,
) {
    if frames.done {
        return;
    }
    frames.count += 1;
    if !frames.requested && frames.count >= config.settle_frames {
        frames.requested = true;
        eprintln!(
            "visual-smoke capturing frame={} screenshot={}",
            frames.count,
            config.screenshot_path.display()
        );
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(config.screenshot_path.clone()))
            .observe(on_visual_screenshot);
        return;
    }
    if frames.requested && frames.count >= config.settle_frames + CAPTURE_GRACE_FRAMES {
        frames.done = true;
        let manifest = capture::VisualManifest {
            scenario: config.scenario.clone(),
            viewport_width: support::VIEWPORT_WIDTH,
            viewport_height: support::VIEWPORT_HEIGHT,
            image_width: 0,
            image_height: 0,
            screenshot_file: file_name(&config.screenshot_path),
            status: "fail".to_string(),
            message: format!(
                "timed out waiting for screenshot; {}",
                capture::describe_paths(&config.artifact_dir, &config.screenshot_path, &config.manifest_path)
            ),
        };
        let _ = capture::write_manifest(&config.artifact_dir, &manifest);
        eprintln!("visual-smoke FAIL timeout {}", manifest.to_json());
        exit.write(AppExit::error());
    }
}

fn on_visual_screenshot(
    capture: On<ScreenshotCaptured>,
    config: Res<VisualConfig>,
    mut frames: ResMut<VisualFrames>,
    mut exit: MessageWriter<AppExit>,
) {
    if frames.done {
        return;
    }
    frames.done = true;
    let image = &capture.image;
    let (width, height) = (image.width(), image.height());
    let data_ok = image.data.as_ref().is_some_and(|data| !data.is_empty());
    // `save_to_disk` is a sibling observer; keep the PNG even if order changes.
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
        ("fail", format!("empty screenshot {width}x{height}, data_ok={data_ok}"))
    } else if file_bytes == 0 {
        ("fail", "screenshot file is missing or empty".to_string())
    } else if let Some(budget) = budget {
        ("fail", budget)
    } else {
        ("pass", format!("captured {width}x{height}, file {file_bytes} bytes"))
    };
    let manifest = capture::VisualManifest {
        scenario: config.scenario.clone(),
        viewport_width: support::VIEWPORT_WIDTH,
        viewport_height: support::VIEWPORT_HEIGHT,
        image_width: width,
        image_height: height,
        screenshot_file: file_name(&config.screenshot_path),
        status: status.to_string(),
        message: format!(
            "{reason}; {}",
            capture::describe_paths(&config.artifact_dir, &config.screenshot_path, &config.manifest_path)
        ),
    };
    let wrote = capture::write_manifest(&config.artifact_dir, &manifest);
    if status == "pass" && wrote.is_ok() {
        eprintln!("visual-smoke PASS {}", manifest.to_json());
        if let Err(e) = capture::cleanup_on_success(&config.artifact_dir) {
            eprintln!("visual-smoke warning: cleanup {} failed: {e}", config.artifact_dir.display());
        } else {
            eprintln!("visual-smoke cleaned {}", config.artifact_dir.display());
        }
        exit.write(AppExit::Success);
    } else {
        eprintln!("visual-smoke FAIL {}", manifest.to_json());
        exit.write(AppExit::error());
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("screenshot.png")
        .to_string()
}

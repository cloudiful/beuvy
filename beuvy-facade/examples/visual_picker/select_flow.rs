//! Multi-step select screenshot scenario over the extracted semantic testkit.
//!
//! Drives the `select-flow` scenario with [`UiTestDriver`]: semantic
//! open/select actions, a `Capture` checkpoint after each transition, and a
//! structured `report.json` binding every screenshot to its selector mapping,
//! snapshot state, layout bounds, action effect, image size, and frame. State
//! assertions come from the testkit snapshot path; screenshots are visual
//! evidence only, so the blank-frame guard still rejects non-presented frames.

use crate::capture;
use crate::runner::{self, VisualConfig};
use crate::support;
use beuvy_automation::UiAutomationPlugin;
use beuvy_automation::testing::{SCENARIO_SELECT_FLOW, UiTestDriver};
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};
use std::path::PathBuf;

const WINDOW_TITLE: &str = "beuvy select-flow smoke";
const REPORT_FILE: &str = "report.json";
const MAX_FRAMES: u64 = 1200;
/// Frames to let the UI settle before each capture, so a presented frame exists.
const SETTLE_FRAMES: u64 = 120;

/// Per-frame orchestration state for the screenshot flow.
#[derive(Resource, Default)]
struct SelectFlowState {
    frames: u64,
    in_flight: bool,
    finished: bool,
    capture_after: Option<u64>,
}

/// Runs the multi-step select scenario in the shared foreground visual window.
pub fn run(config: VisualConfig) -> Result<(), String> {
    capture::prepare_current_dir(&config.artifact_dir)
        .map_err(|e| format!("cannot prepare {}: {e}", config.artifact_dir.display()))?;
    eprintln!(
        "select-flow start scenario={} artifact_dir={} report={}",
        config.scenario,
        config.artifact_dir.display(),
        report_path(&config.artifact_dir).display()
    );
    let driver = UiTestDriver::from_builtin(SCENARIO_SELECT_FLOW)
        .ok_or_else(|| format!("missing builtin scenario {SCENARIO_SELECT_FLOW}"))?;
    let mut app = App::new();
    support::add_visual_plugins(&mut app, WINDOW_TITLE);
    app.add_plugins(UiAutomationPlugin)
        .insert_resource(config)
        .insert_resource(SelectFlowState::default())
        .insert_resource(driver)
        .add_systems(Startup, crate::select_fixture::spawn_fixture)
        .add_systems(Update, tick_select_flow);
    app.run();
    Ok(())
}

fn report_path(dir: &std::path::Path) -> PathBuf {
    dir.join(REPORT_FILE)
}

/// Exposes the run status, resolving the pending capture or ticking the driver.
fn tick_select_flow(world: &mut World) {
    if world.resource::<SelectFlowState>().finished {
        return;
    }
    if let Some(error) = world.resource::<UiTestDriver>().error().map(str::to_string) {
        eprintln!("select-flow driver error: {error}");
        finalize(world);
        return;
    }
    if world.resource::<UiTestDriver>().is_done() {
        finalize(world);
        return;
    }
    let timed_out = {
        let mut state = world.resource_mut::<SelectFlowState>();
        state.frames += 1;
        if state.in_flight {
            return;
        }
        state.frames > MAX_FRAMES
    };
    if timed_out {
        let mut driver = world.remove_resource::<UiTestDriver>().expect("driver");
        driver.fail_capture(format!(
            "scenario did not finish within {MAX_FRAMES} frames"
        ));
        world.insert_resource(driver);
        finalize(world);
        return;
    }
    if world.resource::<UiTestDriver>().capture_pending().is_some() {
        let ready = {
            let mut state = world.resource_mut::<SelectFlowState>();
            match state.capture_after {
                None => {
                    state.capture_after = Some(state.frames + SETTLE_FRAMES);
                    false
                }
                Some(target) => state.frames >= target,
            }
        };
        if !ready {
            return;
        }
        world.resource_mut::<SelectFlowState>().in_flight = true;
        world.resource_mut::<SelectFlowState>().capture_after = None;
        world
            .spawn(Screenshot::primary_window())
            .observe(on_select_capture);
        return;
    }
    world.resource_mut::<SelectFlowState>().capture_after = None;
    let mut driver = world.remove_resource::<UiTestDriver>().expect("driver");
    driver.tick(world);
    world.insert_resource(driver);
}

/// Persists the screenshot and resolves the driver's capture checkpoint.
fn on_select_capture(
    shot: On<ScreenshotCaptured>,
    config: Res<VisualConfig>,
    frames: Res<bevy::diagnostic::FrameCount>,
    mut state: ResMut<SelectFlowState>,
    mut driver: ResMut<UiTestDriver>,
) {
    if state.finished {
        return;
    }
    state.in_flight = false;
    let Some(label) = driver.capture_pending().map(str::to_string) else {
        return;
    };
    let image = &shot.image;
    let (width, height) = (image.width(), image.height());
    let data_ok = image.data.as_ref().is_some_and(|data| !data.is_empty());
    let blank = width == 0 || height == 0 || !data_ok || runner::screenshot_image_blank(image);
    if blank {
        driver.fail_capture(format!(
            "capture '{label}' is blank or empty ({width}x{height}, data_ok={data_ok})"
        ));
        return;
    }
    let file = format!("{label}.png");
    let path = config.artifact_dir.join(&file);
    if let Ok(dynamic) = image.clone().try_into_dynamic() {
        let _ = dynamic.to_rgb8().save(&path);
    }
    driver.resolve_capture(&file, [width, height], u64::from(frames.0));
}

fn finalize(world: &mut World) {
    let config = world.resource::<VisualConfig>().clone();
    let report = world.resource::<UiTestDriver>().report();
    let path = report_path(&config.artifact_dir);
    let wrote = std::fs::write(&path, report.to_json());
    world.resource_mut::<SelectFlowState>().finished = true;
    if report.status == "pass" && wrote.is_ok() {
        eprintln!("select-flow PASS {} {}", path.display(), report.to_json());
        world.write_message(AppExit::Success);
    } else {
        let reason = match wrote {
            Ok(()) => report.message.clone(),
            Err(error) => format!("cannot write {}: {error}", path.display()),
        };
        eprintln!("select-flow FAIL {reason} {}", path.display());
        world.write_message(AppExit::error());
    }
}

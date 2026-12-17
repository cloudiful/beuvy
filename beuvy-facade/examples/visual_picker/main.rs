//! Visual smoke runner: real demo page, fixed viewport, semantic driver,
//! native screenshot via `Screenshot::primary_window`, bounds manifest, auto-exit.

#![allow(
    clippy::chunks_exact_to_as_chunks,
    clippy::manual_is_multiple_of,
    clippy::too_many_arguments,
    clippy::type_complexity,
    dead_code
)]

#[path = "../support/mod.rs"]
mod support;

mod capture;
mod driver;
mod geometry;
mod manifest;
mod picker_records;
mod runner;
#[cfg(test)]
mod runner_tests;
#[cfg(test)]
mod runner_tick_tests;
mod scenarios;
mod select_fixture;
mod select_flow;
#[cfg(test)]
mod window_tests;

use bevy::prelude::*;

/// Repository checkout root: the facade member lives one level below it and
/// the shared `assets/` tree stays there.
const REPO_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const VISUAL_WINDOW_TITLE: &str = "beuvy visual smoke";

fn main() {
    if let Err(message) = anchor_startup() {
        eprintln!("visual-smoke failed: {message}");
        std::process::exit(1);
    }
    if let Err(message) = run() {
        eprintln!("visual-smoke failed: {message}");
        std::process::exit(1);
    }
}

/// Anchor the process to the repository checkout before Bevy/Winit exist.
///
/// Relative artifact paths and asset lookups resolve against the checkout
/// no matter which working directory launched the runner.
fn anchor_startup() -> Result<(), String> {
    std::env::set_current_dir(REPO_ROOT)
        .map_err(|e| format!("cannot anchor to {REPO_ROOT}: {e}"))?;
    // Default the asset root to the checkout unless the caller overrode it
    // explicitly, so asset lookups resolve the same way for every launch.
    // SAFETY: runs here at process startup, before Bevy spawns any thread
    // that could observe the environment.
    if std::env::var_os("BEVY_ASSET_ROOT").is_none() {
        unsafe {
            std::env::set_var("BEVY_ASSET_ROOT", REPO_ROOT);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Syntax {
    Vue,
    #[cfg(feature = "react")]
    Tsx,
}

fn run() -> Result<(), String> {
    let (config, syntax) = parse_args()?;
    let scenario = driver::Scenario::parse(&config.scenario)?;
    if scenario == driver::Scenario::SelectFlow {
        if syntax != Syntax::Vue {
            return Err("select-flow uses a separate Vue fixture".into());
        }
        return select_flow::run(config);
    }
    capture::prepare_current_dir(&config.artifact_dir)
        .map_err(|e| format!("cannot prepare {}: {e}", config.artifact_dir.display()))?;
    eprintln!(
        "visual-smoke start scenario={} settle={} {}",
        config.scenario,
        config.settle_frames,
        capture::describe_paths(
            &config.artifact_dir,
            &config.screenshot_path,
            &config.manifest_path
        )
    );
    eprintln!(
        "visual-smoke viewport={}x{} {}",
        support::VIEWPORT_WIDTH,
        support::VIEWPORT_HEIGHT,
        driver::scenario_help()
    );
    eprintln!(
        "visual-smoke window policy: {}",
        support::describe_visual_window_policy()
    );
    let mut app = App::new();
    match syntax {
        Syntax::Vue => {
            support::install_demo_action_resolver();
            support::configure_visual_app(&mut app, VISUAL_WINDOW_TITLE);
        }
        #[cfg(feature = "react")]
        Syntax::Tsx => {
            support::add_visual_plugins(&mut app, VISUAL_WINDOW_TITLE);
            support::react::add_controls(&mut app);
        }
    }
    app.insert_resource(config.clone())
        .insert_resource(runner::VisualFrames::default())
        .insert_resource(driver::SemanticDriver::new(scenario))
        .add_systems(
            Update,
            (driver::tick_semantic_driver, runner::tick_visual_capture).chain(),
        );
    app.run();
    Ok(())
}

fn parse_args() -> Result<(runner::VisualConfig, Syntax), String> {
    let mut syntax = Syntax::Vue;
    let mut scenario = driver::SCENARIO_INITIAL.to_string();
    let mut artifact_raw: Option<String> = None;
    let mut settle_frames = runner::DEFAULT_SETTLE_FRAMES;
    let mut keep_artifacts = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) => (k.to_string(), Some(v.to_string())),
            None => (arg.clone(), None),
        };
        match key.as_str() {
            "--syntax" => {
                syntax = match inline.or_else(|| args.next()).as_deref() {
                    Some("vue") => Syntax::Vue,
                    #[cfg(feature = "react")]
                    Some("tsx") => Syntax::Tsx,
                    #[cfg(not(feature = "react"))]
                    Some("tsx") => return Err("TSX requires --features react".into()),
                    _ => return Err("--syntax expects vue or tsx".into()),
                };
            }
            "--help" | "-h" => {
                return Err(format!(
                    "usage: visual_picker [--syntax vue|tsx] [--scenario {}] [--artifact-dir target/visual-smoke/<name>] [--settle-frames N] [--keep-artifacts] (default {}; {})",
                    driver::SUPPORTED_SCENARIOS.join("|"),
                    capture::DEFAULT_CURRENT_DIR,
                    driver::scenario_help()
                ));
            }
            "--scenario" => {
                scenario = inline
                    .or_else(|| args.next())
                    .ok_or("--scenario needs a value")?;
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
            "--keep-artifacts" => {
                if inline.is_some() {
                    return Err("--keep-artifacts takes no value".to_string());
                }
                keep_artifacts = true;
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    // Canonicalize via `as_str` so paths/displays use stable naming.
    let parsed = driver::Scenario::parse(&scenario)?;
    let scenario = parsed.as_str().to_string();
    let artifact_dir = capture::resolve_artifact_dir(artifact_raw.as_deref())?;
    Ok((
        runner::VisualConfig {
            screenshot_path: capture::screenshot_path(&artifact_dir, &scenario),
            manifest_path: capture::manifest_path(&artifact_dir),
            scenario,
            artifact_dir,
            settle_frames,
            keep_artifacts,
        },
        syntax,
    ))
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

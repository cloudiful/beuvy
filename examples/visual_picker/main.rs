//! Visual smoke runner: real demo page, fixed viewport, semantic driver,
//! native screenshot via `Screenshot::primary_window`, bounds manifest, auto-exit.

#[path = "../support/mod.rs"]
mod support;

mod capture;
mod driver;
mod geometry;
mod manifest;
mod picker_records;
mod runner;
mod scenarios;
#[cfg(test)]
mod runner_tests;
#[cfg(test)]
mod runner_tick_tests;
#[cfg(test)]
mod window_tests;

use bevy::prelude::*;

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
/// The bundled macOS launcher (`open -g`) starts the app with an unrelated
/// working directory and a minimal environment, so both are derived from
/// the compile-time manifest directory here. Relative artifact paths and
/// asset lookups therefore resolve against the checkout no matter how the
/// process was spawned. Raw macOS launches are refused before any window
/// can steal focus (see [`refuse_raw_macos_launch`]).
fn anchor_startup() -> Result<(), String> {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .map_err(|e| format!("cannot anchor to {}: {e}", env!("CARGO_MANIFEST_DIR")))?;
    // `open -g` does not propagate the developer shell, so default the
    // asset root to the checkout unless the caller overrode it explicitly.
    // SAFETY: runs here at process startup, before Bevy spawns any thread
    // that could observe the environment.
    if std::env::var_os("BEVY_ASSET_ROOT").is_none() {
        unsafe {
            std::env::set_var("BEVY_ASSET_ROOT", env!("CARGO_MANIFEST_DIR"));
        }
    }
    #[cfg(target_os = "macos")]
    refuse_raw_macos_launch()?;
    Ok(())
}

/// True when `exe` runs from inside a `*.app/Contents/MacOS/` bundle.
///
/// Pure path logic (no platform behavior) so headless tests cover it on
/// every OS; only macOS wires it into startup via
/// [`refuse_raw_macos_launch`].
pub(crate) fn is_bundled_app_launch(exe: &std::path::Path) -> bool {
    let mut parts = exe.components().rev();
    // Executable file itself.
    if parts.next().is_none() {
        return false;
    }
    let macos = parts.next().is_some_and(|part| part.as_os_str() == "MacOS");
    let contents = parts
        .next()
        .is_some_and(|part| part.as_os_str() == "Contents");
    let bundle = parts.next().is_some_and(|part| {
        std::path::Path::new(part.as_os_str())
            .extension()
            .is_some_and(|ext| ext == "app")
    });
    macos && contents && bundle
}

/// Refuse raw Mach-O launches on macOS before any window/plugin exists.
///
/// A raw executable always activates on launch: it steals desktop focus
/// and its screenshots capture blank frames while the runner still reports
/// PASS. macOS runs must go through the bundled `LSUIElement` launcher
/// (`examples/visual_picker/run_macos.sh`), which starts the same binary
/// with `open -g` so the previous app keeps focus.
#[cfg(target_os = "macos")]
fn refuse_raw_macos_launch() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot locate executable: {e}"))?;
    if is_bundled_app_launch(&exe) {
        return Ok(());
    }
    Err(format!(
        "refusing raw executable launch on macOS ({} steals focus and captures blank frames); \
         launch the bundled app instead: \
         examples/visual_picker/run_macos.sh --args --scenario <name> --artifact-dir target/visual-smoke/<name>",
        exe.display()
    ))
}

fn run() -> Result<(), String> {
    let config = parse_args()?;
    let scenario = driver::Scenario::parse(&config.scenario)?;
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
        "visual-smoke page bytes={} viewport={}x{} {}",
        support::page_source().len(),
        support::VIEWPORT_WIDTH,
        support::VIEWPORT_HEIGHT,
        driver::scenario_help()
    );
    eprintln!(
        "visual-smoke window policy: {}",
        support::describe_visual_window_policy()
    );
    support::install_demo_action_resolver();
    let mut app = App::new();
    support::configure_visual_app(&mut app, VISUAL_WINDOW_TITLE);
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

fn parse_args() -> Result<runner::VisualConfig, String> {
    let mut scenario = driver::SCENARIO_INITIAL.to_string();
    let mut artifact_raw: Option<String> = None;
    let mut settle_frames = runner::DEFAULT_SETTLE_FRAMES;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) => (k.to_string(), Some(v.to_string())),
            None => (arg.clone(), None),
        };
        match key.as_str() {
            "--help" | "-h" => {
                return Err(format!(
                    "usage: visual_picker [--scenario {}] [--artifact-dir target/visual-smoke/<name>] [--settle-frames N] (default {}; {})",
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
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    // Canonicalize via `as_str` so paths/displays use stable naming.
    let parsed = driver::Scenario::parse(&scenario)?;
    let scenario = parsed.as_str().to_string();
    let artifact_dir = capture::resolve_artifact_dir(artifact_raw.as_deref())?;
    Ok(runner::VisualConfig {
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

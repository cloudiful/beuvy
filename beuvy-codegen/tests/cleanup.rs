//! Stale-file cleanup for mode switches: only known generated paths are removed.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use beuvy_codegen::{
    CodegenError, GeneratedFiles, GeneratorConfig, ToolchainVersions, UiSchema, UiWorkspaceMode,
    generate, write_files,
};

fn config(mode: UiWorkspaceMode) -> GeneratorConfig {
    GeneratorConfig {
        ui_root: PathBuf::from("ui"),
        mode,
        generated_dir: PathBuf::from("ui/src/generated"),
        package_name: "@demo/ui".to_string(),
        generate_command: "cargo run --example codegen_minimal -- --write-fixture".to_string(),
        toolchain: ToolchainVersions::default(),
    }
}

fn empty_schema() -> UiSchema {
    UiSchema {
        actions: Vec::new(),
        pages: Vec::new(),
    }
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_temp_dir(label: &str) -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "beuvy-codegen-{}-{}-{counter}",
        label,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn preflight_path() -> &'static Path {
    Path::new("ui/scripts/require-node.js")
}

fn shim_path() -> &'static Path {
    Path::new("ui/src/shims/vue-lite.ts")
}

#[test]
fn full_mode_declares_the_lite_shim_as_stale() {
    let lite = generate(&empty_schema(), &config(UiWorkspaceMode::Lite)).expect("lite generate");
    assert!(lite.files.contains_key(shim_path()));
    assert_eq!(lite.stale_files, vec![PathBuf::from(preflight_path())]);

    let full = generate(&empty_schema(), &config(UiWorkspaceMode::Full)).expect("full generate");
    assert!(!full.files.contains_key(shim_path()));
    assert_eq!(
        full.stale_files,
        vec![PathBuf::from(preflight_path()), PathBuf::from(shim_path())]
    );
}

#[test]
fn refresh_removes_stale_preflight_and_keeps_unknown_files() {
    let repo_root = unique_temp_dir("preflight-cleanup");
    let preflight_dir = repo_root.join("ui/scripts");
    std::fs::create_dir_all(&preflight_dir).expect("mkdir");
    let preflight = repo_root.join(preflight_path());
    std::fs::write(&preflight, "legacy preflight\n").expect("legacy preflight");

    write_files(
        &repo_root,
        &generate(&empty_schema(), &config(UiWorkspaceMode::Lite)).expect("lite generate"),
    )
    .expect("lite write");

    assert!(
        !preflight.exists(),
        "regeneration must delete the stale generated preflight"
    );
    assert!(
        preflight_dir.is_dir(),
        "cleanup must not remove the scripts directory"
    );

    let _ = std::fs::remove_dir_all(&repo_root);
}

#[test]
fn full_refresh_removes_stale_shim_and_keeps_unknown_files() {
    let repo_root = unique_temp_dir("full-cleanup");
    write_files(
        &repo_root,
        &generate(&empty_schema(), &config(UiWorkspaceMode::Lite)).expect("lite generate"),
    )
    .expect("lite write");
    let shim = repo_root.join(shim_path());
    assert!(shim.is_file(), "lite write should materialize the shim");

    let manual = repo_root.join("ui/src/generated/ui-actions/manual-helper.ts");
    std::fs::create_dir_all(manual.parent().expect("parent")).expect("mkdir");
    std::fs::write(&manual, "export const manual = true;\n").expect("manual file");

    write_files(
        &repo_root,
        &generate(&empty_schema(), &config(UiWorkspaceMode::Full)).expect("full generate"),
    )
    .expect("full write");

    assert!(
        !shim.exists(),
        "full refresh must delete the stale lite shim"
    );
    assert!(manual.is_file(), "unknown files must never be deleted");

    let _ = std::fs::remove_dir_all(&repo_root);
}

#[test]
fn lite_refresh_regenerates_the_shim_after_full() {
    let repo_root = unique_temp_dir("lite-refresh");
    write_files(
        &repo_root,
        &generate(&empty_schema(), &config(UiWorkspaceMode::Full)).expect("full generate"),
    )
    .expect("full write");

    write_files(
        &repo_root,
        &generate(&empty_schema(), &config(UiWorkspaceMode::Lite)).expect("lite generate"),
    )
    .expect("lite write");

    assert!(
        repo_root.join(shim_path()).is_file(),
        "lite refresh must regenerate the shim"
    );

    let _ = std::fs::remove_dir_all(&repo_root);
}

#[test]
fn write_files_rejects_unsafe_stale_paths() {
    let repo_root = unique_temp_dir("stale-unsafe");
    let mut files = GeneratedFiles::default();
    files.stale_files.push(PathBuf::from("../escape.ts"));

    let error = write_files(&repo_root, &files).expect_err("unsafe stale path");
    assert!(matches!(error, CodegenError::ParentTraversal { .. }));
    assert!(!repo_root.exists() || std::fs::read_dir(&repo_root).map_or(0, |d| d.count()) == 0);

    let _ = std::fs::remove_dir_all(&repo_root);
}

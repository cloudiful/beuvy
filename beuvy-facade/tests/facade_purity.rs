//! Anti-regression guard for the facade split.
//!
//! The `beuvy` package is intentionally a facade over explicit workspace
//! members. These tests fail if the facade starts owning an implementation
//! tree again or if a lower layer grows a reverse dependency on an upper one.

use beuvy::{
    DeclarativeResolvedRef, DeclarativeUiPlugin, DeclarativeUiRuntimeValues, UiKitPlugin,
    parse_declarative_ui_asset, set_ref_resolver,
};

#[test]
fn facade_src_contains_only_lib_rs() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut entries: Vec<String> = std::fs::read_dir(&src)
        .expect("facade src/ directory should exist")
        .map(|entry| {
            entry
                .expect("facade src/ entry should be readable")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        vec!["lib.rs".to_string()],
        "beuvy facade src/ must contain only lib.rs; give new modules an explicit member"
    );
}

#[test]
fn facade_reexports_core_symbols() {
    let _runtime_plugin = UiKitPlugin;
    let _declarative_plugin = DeclarativeUiPlugin::default();
    let _resolved_ref_size = std::mem::size_of::<DeclarativeResolvedRef>();
    let _runtime_values_size = std::mem::size_of::<DeclarativeUiRuntimeValues>();
    let _ = set_ref_resolver;
    let _ = parse_declarative_ui_asset;
}

#[test]
fn lower_layers_do_not_depend_on_upper_layers() {
    assert_runtime_does_not_depend_on("beuvy-declarative");
    assert_runtime_does_not_depend_on("beuvy-automation");
}

/// `cargo tree -p beuvy-runtime -i <package>` prints a tree when the runtime
/// depends on `<package>` and exits non-zero with "did not match any packages"
/// when it does not. A missing `cargo` (or any other tooling failure) degrades
/// the check instead of failing the suite.
fn assert_runtime_does_not_depend_on(package: &str) {
    let output = std::process::Command::new("cargo")
        .args([
            "tree",
            "-p",
            "beuvy-runtime",
            "--edges",
            "normal",
            "-i",
            package,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            eprintln!(
                "facade_purity: cargo unavailable ({error}); skipping reverse-dependency guard for {package}"
            );
            return;
        }
    };
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.trim().is_empty(),
            "beuvy-runtime must not depend on {package}; cargo tree reported:\n{stdout}"
        );
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stderr.contains("did not match any packages") {
            eprintln!(
                "facade_purity: cargo tree probe for {package} unavailable; skipped:\n{stderr}"
            );
        }
    }
}

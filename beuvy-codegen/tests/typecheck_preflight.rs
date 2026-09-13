//! Behavioral regression for the generated `scripts/require-node.js` preflight.
//!
//! `vue-tsc` needs the real Node runtime; when `node` is absent Bun's script
//! runner injects its own `node` shim, so `bun run typecheck` would otherwise
//! exit 0 without checking any `.vue` file. The generated preflight must reject
//! both a missing binary and a Bun-backed shim, and accept a real Node. The
//! test drives the generated helper through `bun`, so it needs neither an
//! installed Vue toolchain nor a real Node binary.
//!
//! This target also hosts the codegen edge-case assertions (dynamic JSON
//! escaping and surrogate-pair decoding) so `generation.rs` stays within the
//! repository file-size cap.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use beuvy_codegen::{
    GeneratedFiles, GeneratorConfig, ToolchainVersions, UiActionSpec, UiField, UiSchema, UiType,
    UiWorkspaceMode, generate,
};

mod support;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn config() -> GeneratorConfig {
    GeneratorConfig {
        ui_root: PathBuf::from("ui"),
        mode: UiWorkspaceMode::Lite,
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

fn generated() -> GeneratedFiles {
    generate(&empty_schema(), &config()).expect("generate")
}

fn generated_at<'a>(files: &'a GeneratedFiles, path: &str) -> &'a str {
    files
        .files
        .get(Path::new(path))
        .unwrap_or_else(|| panic!("missing generated file `{path}`"))
        .as_str()
}

fn write_generated(dir: &Path, relative: &str, files: &GeneratedFiles) -> PathBuf {
    let path = dir.join(relative);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    let contents = files
        .files
        .get(Path::new(relative))
        .unwrap_or_else(|| panic!("missing generated file `{relative}`"));
    std::fs::write(&path, contents).expect("write generated file");
    path
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "beuvy-codegen-{}-{}-{counter}",
        label,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let plain = directory.join(binary);
        if plain.is_file() {
            return Some(plain);
        }
        if cfg!(windows) {
            let exe = directory.join(format!("{binary}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

fn run(bun: &Path, args: &[&str], current_dir: Option<&Path>, path_dir: &Path) -> Output {
    let mut command = Command::new(bun);
    command.args(args).env("PATH", path_dir);
    if let Some(current_dir) = current_dir {
        command.current_dir(current_dir);
    }
    command.output().expect("spawn bun")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn preflight_rejects_a_missing_node_and_a_bun_backed_shim() {
    let Some(bun) = find_in_path("bun") else {
        eprintln!("skipping require-node preflight test: `bun` is not on PATH");
        return;
    };
    let files = generated();
    let dir = unique_temp_dir("preflight-reject");
    let script = write_generated(&dir, "ui/scripts/require-node.js", &files);

    // No `node` at all: `Bun.which` resolves nothing and the preflight fails.
    let empty = dir.join("empty-path");
    std::fs::create_dir_all(&empty).expect("empty path dir");
    let missing = run(&bun, &[script.to_str().unwrap()], None, &empty);
    assert!(
        !missing.status.success(),
        "a missing node must fail the preflight instead of passing silently"
    );
    assert!(
        stderr(&missing).contains("real `node`"),
        "error must name the Node requirement: {}",
        stderr(&missing)
    );

    // `bun run` injects a Bun-backed `node` shim when node is absent; end-to-end
    // `typecheck` must still exit non-zero with the preflight error.
    let workspace = dir.join("workspace");
    write_generated(&workspace, "ui/package.json", &files);
    write_generated(&workspace, "ui/scripts/require-node.js", &files);
    let bun_dir = bun.parent().expect("bun parent").to_path_buf();
    let shim = run(
        &bun,
        &["run", "typecheck"],
        Some(&workspace.join("ui")),
        &bun_dir,
    );
    assert!(
        !shim.status.success(),
        "a Bun-backed node shim must not satisfy `bun run typecheck`"
    );
    assert!(
        stderr(&shim).contains("real `node`"),
        "`bun run typecheck` must surface the preflight error: {}",
        stderr(&shim)
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn preflight_accepts_a_node_like_binary() {
    let Some(bun) = find_in_path("bun") else {
        eprintln!("skipping require-node preflight test: `bun` is not on PATH");
        return;
    };
    let files = generated();
    let dir = unique_temp_dir("preflight-accept");
    let script = write_generated(&dir, "ui/scripts/require-node.js", &files);

    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).expect("bin dir");
    #[cfg(windows)]
    let stub = {
        let stub = bin.join("node.cmd");
        std::fs::write(&stub, "@exit /b 0\r\n").expect("windows stub");
        stub
    };
    #[cfg(not(windows))]
    let stub = {
        let stub = bin.join("node");
        std::fs::write(&stub, "#!/bin/sh\nexit 0\n").expect("unix stub");
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&stub).expect("stub").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&stub, permissions).expect("stub permissions");
        stub
    };
    assert!(stub.is_file());

    let accepted = run(&bun, &[script.to_str().unwrap()], None, &bin);
    assert!(
        accepted.status.success(),
        "a real Node must pass the preflight: {}",
        stderr(&accepted)
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn package_json_escapes_dynamic_strings() {
    let config = support::escaping_config();
    let files = generate(&empty_schema(), &config).expect("generate");
    let package = generated_at(&files, "ui'root/package.json");

    for escaped in [
        "\\\"pkg",
        "\\\\erator",
        "\\nline",
        "\\ttab",
        "--ui-root 'ui'\\\"'\\\"'root'",
    ] {
        assert!(package.contains(escaped), "missing JSON escape `{escaped}`");
    }

    support::assert_package_json_round_trips(package, &config);
}

#[test]
fn json_parser_decodes_surrogate_pairs() {
    assert_eq!(support::parse(r#""\uD83D\uDE00""#).as_str(), "\u{1F600}");
    assert_eq!(
        support::parse(r#""\u4F60\u597D""#).as_str(),
        "\u{4F60}\u{597D}"
    );
}

#[test]
#[should_panic(expected = "lone low surrogate")]
fn json_parser_rejects_lone_low_surrogate() {
    support::parse(r#""\uDE00""#);
}

#[test]
#[should_panic(expected = "must be followed by a low surrogate")]
fn json_parser_rejects_lone_high_surrogate() {
    support::parse(r#""\uD83D""#);
}

#[test]
fn action_ids_and_literals_use_json_escapes() {
    let id = "weird\"id\\with\ncontrol\u{1}";
    let schema = UiSchema {
        actions: vec![UiActionSpec {
            id: id.to_string(),
            domain: "System".to_string(),
            ts_name: "weirdAction".to_string(),
            params: vec![UiField {
                name: "kind".to_string(),
                ty: UiType::LiteralUnion(vec!["a\"b\\c".to_string()]),
            }],
        }],
        pages: Vec::new(),
    };
    let files = generate(&schema, &config()).expect("generate");

    let types = generated_at(&files, "ui/src/generated/ui-actions/types.ts");
    assert!(
        types.contains(r#"| "weird\"id\\with\ncontrol\u0001""#),
        "action id union must be JSON-escaped: {types}"
    );
    assert!(
        types.contains(
            r#"| { actionId: "weird\"id\\with\ncontrol\u0001"; params: { kind: "a\"b\\c" } }"#
        ),
        "action object literal must be JSON-escaped: {types}"
    );

    let system = generated_at(&files, "ui/src/generated/ui-actions/system.ts");
    assert!(
        system.contains(r#"actionId: "weird\"id\\with\ncontrol\u0001""#),
        "action helper must be JSON-escaped: {system}"
    );
}

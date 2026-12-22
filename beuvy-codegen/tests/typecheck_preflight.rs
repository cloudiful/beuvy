//! This target also hosts the codegen edge-case assertions (dynamic JSON
//! escaping and surrogate-pair decoding) so `generation.rs` stays within the
//! repository file-size cap.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use beuvy_codegen::{
    GeneratedFiles, GeneratorConfig, ToolchainVersions, UiActionSpec, UiField, UiSchema, UiType,
    UiWorkspaceMode, generate, write_files,
};

mod support;

const VALID_PAGE: &str = r#"<template>
  <div class="w-full h-full flex-col">
    <h1 class="text-title">{{ heading }}</h1>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";

const heading = computed(() => "hello");
</script>
"#;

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

fn find_bun() -> Option<PathBuf> {
    #[cfg(unix)]
    {
        let preferred = PathBuf::from("/usr/bin/bun");
        if preferred.is_file() {
            return Some(preferred);
        }
    }
    find_in_path("bun")
}

fn is_ci() -> bool {
    ["CI", "GITEA_ACTIONS", "FORGEJO_ACTIONS", "GITHUB_ACTIONS"]
        .iter()
        .any(|key| {
            std::env::var(key)
                .map(|value| !value.is_empty() && !value.eq_ignore_ascii_case("false"))
                .unwrap_or(false)
        })
}

fn find_bun_or_skip(label: &str) -> Option<PathBuf> {
    match find_bun() {
        Some(bun) => Some(bun),
        None => {
            if is_ci() {
                panic!("{label}: `bun` is not on PATH in CI");
            }
            eprintln!("skipping {label}: `bun` is not on PATH");
            None
        }
    }
}

fn write_workspace(dir: &Path, page: &str) {
    let files = generated();
    write_files(dir, &files).expect("write generated workspace");
    let page_path = dir.join("ui/pages/home.vue");
    std::fs::create_dir_all(page_path.parent().expect("page parent")).expect("create pages");
    std::fs::write(page_path, page).expect("write page");
}

fn install_mapper_offline(bun: &Path, dir: &Path) -> Result<(), String> {
    let install_dir = dir.join("mapper-install");
    std::fs::create_dir_all(&install_dir).expect("create install dir");
    std::fs::write(
        install_dir.join("package.json"),
        r#"{"name":"mapper-install","private":true,"devDependencies":{"@chatium/vue-ts-mapper-rs":"0.2.7"}}"#,
    )
    .expect("write install package.json");
    let path_dir = bun.parent().expect("bun parent");
    let output = Command::new(bun)
        .args(["install", "--offline"])
        .current_dir(&install_dir)
        .env("PATH", path_dir)
        .output()
        .expect("spawn bun install");
    if !output.status.success() {
        return Err(format!(
            "mapper 0.2.7 is not available in the offline Bun cache: {}",
            output_text(&output)
        ));
    }
    std::fs::rename(
        install_dir.join("node_modules"),
        dir.join("ui/node_modules"),
    )
    .map_err(|error| format!("cannot move installed mapper into the workspace: {error}"))
}

fn run_typecheck(bun: &Path, dir: &Path) -> Output {
    Command::new(bun)
        .args(["run", "typecheck"])
        .current_dir(dir.join("ui"))
        .env("PATH", bun.parent().expect("bun parent"))
        .output()
        .expect("spawn bun run typecheck")
}

fn output_text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn prepared_workspace(label: &str, page: &str) -> Option<(PathBuf, PathBuf)> {
    let bun = find_bun_or_skip(label)?;
    let dir = unique_temp_dir(label);
    write_workspace(&dir, page);
    if let Err(error) = install_mapper_offline(&bun, &dir) {
        let _ = std::fs::remove_dir_all(&dir);
        if is_ci() {
            panic!("{label}: {error}");
        }
        eprintln!("skipping {label}: {error}");
        return None;
    }
    Some((bun, dir))
}

#[test]
fn typecheck_accepts_a_valid_vue_workspace() {
    let Some((bun, dir)) = prepared_workspace("typecheck-valid", VALID_PAGE) else {
        return;
    };
    let output = run_typecheck(&bun, &dir);
    assert!(
        output.status.success(),
        "valid Vue workspace must pass bun check: {}",
        output_text(&output)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn typecheck_rejects_a_bad_template() {
    let page = VALID_PAGE.replace("{{ heading }}", "{{ heading.toFixed() }}");
    let Some((bun, dir)) = prepared_workspace("typecheck-bad-template", &page) else {
        return;
    };
    let output = run_typecheck(&bun, &dir);
    let text = output_text(&output);
    assert!(
        !output.status.success(),
        "a bad Vue template must fail bun check"
    );
    assert!(
        text.contains("Property 'toFixed' does not exist on type 'string'"),
        "the template error must be reported: {text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn typecheck_rejects_a_bad_script() {
    let page = VALID_PAGE.replace(
        "const heading = computed(() => \"hello\");",
        "const heading = computed(() => \"hello\");\nconst broken: number = \"no\";",
    );
    let Some((bun, dir)) = prepared_workspace("typecheck-bad-script", &page) else {
        return;
    };
    let output = run_typecheck(&bun, &dir);
    let text = output_text(&output);
    assert!(
        !output.status.success(),
        "a bad Vue script must fail bun check"
    );
    assert!(
        text.contains("TS2322"),
        "the script error must be reported: {text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn typecheck_reports_a_missing_mapper() {
    let Some(bun) = find_bun_or_skip("missing-mapper test") else {
        return;
    };
    let dir = unique_temp_dir("typecheck-missing-mapper");
    write_workspace(&dir, VALID_PAGE);
    let output = run_typecheck(&bun, &dir);
    let text = output_text(&output);
    assert!(
        !output.status.success(),
        "a missing content mapper must fail bun check"
    );
    assert!(
        text.contains("@chatium/vue-ts-mapper-rs") && text.contains("could not be resolved"),
        "the missing mapper must be reported: {text}"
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

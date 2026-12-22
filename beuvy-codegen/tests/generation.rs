use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use beuvy_codegen::{
    CodegenError, GeneratedFiles, GeneratorConfig, ToolchainVersions, UiActionSpec, UiField,
    UiPageSpec, UiSchema, UiType, UiWorkspaceMode, generate, write_files,
};

mod support;

fn config(mode: UiWorkspaceMode) -> GeneratorConfig {
    GeneratorConfig {
        ui_root: PathBuf::from("ui"),
        mode,
        generated_dir: PathBuf::from("ui/src/generated"),
        package_name: "@demo/ui".to_string(),
        generate_command: "cargo run --manifest-path '../Cargo.toml' --bin generate-ui --"
            .to_string(),
        toolchain: ToolchainVersions::default(),
    }
}

fn sample_schema() -> UiSchema {
    UiSchema {
        actions: vec![
            UiActionSpec {
                id: "system.save_game".to_string(),
                domain: "System".to_string(),
                ts_name: "systemSaveGame".to_string(),
                params: vec![UiField {
                    name: "slot".to_string(),
                    ty: UiType::LiteralUnion(vec!["1".to_string(), "2".to_string()]),
                }],
            },
            UiActionSpec {
                id: "system.quit".to_string(),
                domain: "System".to_string(),
                ts_name: "systemQuit".to_string(),
                params: vec![],
            },
            UiActionSpec {
                id: "instant_message.select".to_string(),
                domain: "InstantMessage".to_string(),
                ts_name: "instantMessageSelect".to_string(),
                params: vec![UiField {
                    name: "index".to_string(),
                    ty: UiType::Number,
                }],
            },
        ],
        pages: vec![UiPageSpec {
            interface_name: "SystemPageProps".to_string(),
            asset_path: "ui/pages/system/index.vue".to_string(),
            props: UiType::Object(vec![
                UiField {
                    name: "label".to_string(),
                    ty: UiType::String,
                },
                UiField {
                    name: "slot".to_string(),
                    ty: UiType::Named("SaveSlot".to_string()),
                },
                UiField {
                    name: "tags".to_string(),
                    ty: UiType::Array(Box::new(UiType::Object(vec![UiField {
                        name: "text".to_string(),
                        ty: UiType::String,
                    }]))),
                },
                UiField {
                    name: "maybe".to_string(),
                    ty: UiType::Optional(Box::new(UiType::Number)),
                },
            ]),
        }],
    }
}

fn at<'a>(files: &'a GeneratedFiles, path: &str) -> &'a str {
    files
        .files
        .get(Path::new(path))
        .unwrap_or_else(|| panic!("missing generated file `{path}`"))
        .as_str()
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

#[test]
fn lite_workspace_uses_local_vue_shim() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Lite)).expect("generate");

    assert!(
        files
            .files
            .contains_key(Path::new("ui/src/shims/vue-lite.ts"))
    );
    let tsconfig = at(&files, "ui/tsconfig.json");
    assert!(tsconfig.contains("\"vue\": [\"./src/shims/vue-lite.ts\"]"));
    let package = at(&files, "ui/package.json");
    assert!(!package.contains("\"vue\": \"^3.5.42\""));
    assert!(package.contains("\"@chatium/vue-ts-mapper-rs\": \"0.2.7\""));
    assert!(package.contains("\"typescript\": \"^7.1.2\""));
    assert!(!package.contains("\"vue-tsc\""));
}

#[test]
fn full_workspace_uses_real_vue_package() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Full)).expect("generate");

    assert!(
        !files
            .files
            .contains_key(Path::new("ui/src/shims/vue-lite.ts"))
    );
    let tsconfig = at(&files, "ui/tsconfig.json");
    assert!(tsconfig.contains("\"types\": [\"vue\"]"));
    let package = at(&files, "ui/package.json");
    assert!(package.contains("\"vue\": \"^3.5.42\""));
    assert!(package.contains("\"@chatium/vue-ts-mapper-rs\": \"0.2.7\""));
}

#[test]
fn tsconfig_has_no_base_url_and_uses_relative_paths() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Lite)).expect("generate");
    let tsconfig = at(&files, "ui/tsconfig.json");

    assert!(!tsconfig.contains("baseUrl"));
    assert!(tsconfig.contains("\"@/*\": [\"./src/*\"]"));
    assert!(tsconfig.contains("\"include\""));
}

#[test]
fn package_json_scripts_use_generate_command_and_mode() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Full)).expect("generate");
    let package = at(&files, "ui/package.json");

    assert!(package.contains("\"name\": \"@demo/ui\""));
    assert!(package.contains("--mode full --ui-root 'ui'"));
    assert!(package.contains("--mode lite --ui-root 'ui'"));
    assert!(package.contains("cargo run --manifest-path '../Cargo.toml' --bin generate-ui --"));
    assert!(package.contains("\"@vue/compiler-sfc\": \"^3.5.42\""));
    assert!(package.contains("\"postcss\": \"^8.5.28\""));
    assert!(package.contains("\"tailwindcss\": \"^4.3.3\""));
    assert!(package.contains("\"typescript\": \"^7.1.2\""));
    assert!(package.contains("\"@chatium/vue-ts-mapper-rs\": \"0.2.7\""));
}

#[test]
fn package_json_typechecks_vue_workspaces_with_bun_check_and_mapper() {
    for mode in [UiWorkspaceMode::Lite, UiWorkspaceMode::Full] {
        let files = generate(&sample_schema(), &config(mode)).expect("generate");
        let package = at(&files, "ui/package.json");

        assert!(
            package.contains("\"typecheck\": \"bun check --runExternalCode --no-script\""),
            "typecheck must run bun check with the content mapper enabled"
        );
        assert!(
            !files
                .files
                .contains_key(Path::new("ui/scripts/require-node.js")),
            "the obsolete Node preflight must not be generated"
        );
        assert!(
            files
                .stale_files
                .contains(&PathBuf::from("ui/scripts/require-node.js")),
            "existing Node preflight files must be marked stale"
        );
        let tsconfig = at(&files, "ui/tsconfig.json");
        assert!(tsconfig.contains("\"contentMappers\": ["));
        assert!(tsconfig.contains("\"package\": \"@chatium/vue-ts-mapper-rs\""));
        assert!(tsconfig.contains("\"extensions\": [\".vue\"]"));
        assert!(tsconfig.contains("\"languageFeatures\": false"));
        assert!(tsconfig.contains("\"strictTemplates\": true"));
    }
}

#[test]
fn package_json_typechecks_tsx_workspaces_with_bun_check_without_mapper() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Tsx)).expect("generate");
    let package = at(&files, "ui/package.json");
    let tsconfig = at(&files, "ui/tsconfig.json");

    assert!(package.contains("\"typecheck\": \"bun check --no-script\""));
    assert!(package.contains("\"typescript\": \"^7.1.2\""));
    assert!(!package.contains("@chatium/vue-ts-mapper-rs"));
    assert!(!tsconfig.contains("contentMappers"));
}

#[test]
fn actions_render_types_domain_files_and_globals() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Lite)).expect("generate");

    let types = at(&files, "ui/src/generated/ui-actions/types.ts");
    assert!(types.contains("export type UiActionId ="));
    assert!(types.contains("  | \"system.save_game\""));
    assert!(types.contains("export type UiAction ="));
    assert!(types.contains("{ actionId: \"system.quit\"; params: Record<string, never> }"));

    let system = at(&files, "ui/src/generated/ui-actions/system.ts");
    assert!(system.contains("import type { UiAction } from \"./types\";"));
    assert!(system.contains("export function systemSaveGame(slot: 1 | 2): UiAction {"));
    assert!(system.contains("params: { slot: slot }"));
    assert!(system.contains("export function systemQuit(): UiAction {"));
    assert!(system.contains("params: {  }"));

    assert!(
        files
            .files
            .contains_key(Path::new("ui/src/generated/ui-actions/instant-message.ts"))
    );

    let index = at(&files, "ui/src/generated/ui-actions/index.ts");
    assert!(index.contains("export * from \"./types\";"));
    assert!(index.contains("export * from \"./system\";"));
    assert!(index.contains("export * from \"./instant-message\";"));

    let globals = at(&files, "ui/src/generated/ui-actions/globals.d.ts");
    assert!(globals.contains("const systemSaveGame: typeof __systemSaveGame;"));
    assert!(globals.contains("export {};"));
}

#[test]
fn pages_render_named_interfaces_and_index() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Lite)).expect("generate");

    let pages = at(&files, "ui/src/generated/page-props/pages.ts");
    assert!(pages.contains("export interface SystemPageProps {"));
    assert!(pages.contains("  label: string;"));
    assert!(pages.contains("  slot: SaveSlot;"));
    assert!(pages.contains("  tags: Array<{ text: string }>;"));
    assert!(pages.contains("  maybe?: number;"));
    assert!(pages.contains("ui/pages/system/index.vue"));

    let index = at(&files, "ui/src/generated/page-props/index.ts");
    assert!(index.contains("export * from \"./pages\";"));
}

#[test]
fn src_index_reexports_generated_directories() {
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Lite)).expect("generate");
    let index = at(&files, "ui/src/index.ts");

    assert!(index.contains("export * from \"./generated/ui-actions\";"));
    assert!(index.contains("export * from \"./generated/page-props\";"));
    assert!(files.files.contains_key(Path::new("ui/src/env.d.ts")));
}

#[test]
fn generate_is_deterministic() {
    let first = generate(&sample_schema(), &config(UiWorkspaceMode::Full)).expect("first");
    let second = generate(&sample_schema(), &config(UiWorkspaceMode::Full)).expect("second");
    assert_eq!(first, second);
}

#[test]
fn write_files_materializes_and_is_idempotent() {
    let repo_root = unique_temp_dir("write");
    let files = generate(&sample_schema(), &config(UiWorkspaceMode::Lite)).expect("generate");

    write_files(&repo_root, &files).expect("first write");
    let first_package = std::fs::read_to_string(repo_root.join("ui/package.json")).expect("read");
    write_files(&repo_root, &files).expect("second write");
    let second_package = std::fs::read_to_string(repo_root.join("ui/package.json")).expect("read");

    assert_eq!(first_package, second_package);
    assert!(
        repo_root
            .join("ui/src/generated/ui-actions/types.ts")
            .is_file()
    );
    assert!(repo_root.join("ui/src/env.d.ts").is_file());

    let _ = std::fs::remove_dir_all(&repo_root);
}

#[test]
fn rejects_absolute_ui_root() {
    let mut config = config(UiWorkspaceMode::Lite);
    config.ui_root = repo_absolute_path();
    let error = generate(&sample_schema(), &config).expect_err("absolute ui_root");

    assert!(matches!(
        error,
        CodegenError::AbsolutePath {
            field: "ui_root",
            ..
        }
    ));
}

#[test]
fn rejects_parent_traversal_ui_root() {
    let mut config = config(UiWorkspaceMode::Lite);
    config.ui_root = PathBuf::from("../outside");
    let error = generate(&sample_schema(), &config).expect_err("traversal ui_root");

    assert!(matches!(
        error,
        CodegenError::ParentTraversal {
            field: "ui_root",
            ..
        }
    ));
}

#[test]
fn rejects_node_modules_root() {
    let mut config = config(UiWorkspaceMode::Lite);
    config.ui_root = PathBuf::from("ui/node_modules/frontend");
    let error = generate(&sample_schema(), &config).expect_err("node_modules ui_root");

    assert!(matches!(
        error,
        CodegenError::NodeModulesPath {
            field: "ui_root",
            ..
        }
    ));
}

#[test]
fn rejects_absolute_generated_dir() {
    let mut config = config(UiWorkspaceMode::Lite);
    config.generated_dir = repo_absolute_path();
    let error = generate(&sample_schema(), &config).expect_err("absolute generated_dir");

    assert!(matches!(
        error,
        CodegenError::AbsolutePath {
            field: "generated_dir",
            ..
        }
    ));
}

#[test]
fn write_files_rejects_unsafe_output_paths() {
    let repo_root = unique_temp_dir("unsafe");
    for unsafe_path in [
        repo_absolute_path().join("x.ts"),
        PathBuf::from("../escape.ts"),
        PathBuf::from("ui/node_modules/pkg/x.ts"),
    ] {
        let mut files = GeneratedFiles::default();
        files
            .files
            .insert(unsafe_path.clone(), "export {};\n".to_string());
        let error = write_files(&repo_root, &files).expect_err("unsafe output path");
        assert!(matches!(
            error,
            CodegenError::AbsolutePath { .. }
                | CodegenError::ParentTraversal { .. }
                | CodegenError::NodeModulesPath { .. }
        ));
    }
    assert!(!repo_root.exists() || std::fs::read_dir(&repo_root).map_or(0, |d| d.count()) == 0);
    let _ = std::fs::remove_dir_all(&repo_root);
}

#[test]
fn toolchain_defaults_are_pinned() {
    let toolchain = ToolchainVersions::default();
    assert_eq!(toolchain.vue, "^3.5.42");
    assert_eq!(toolchain.compiler_sfc, "^3.5.42");
    assert_eq!(toolchain.postcss, "^8.5.28");
    assert_eq!(toolchain.tailwindcss, "^4.3.3");
    assert_eq!(toolchain.typescript, "^7.1.2");
    assert_eq!(toolchain.vue_ts_mapper, "0.2.7");
}

#[test]
fn optional_types_deduplicate_undefined_and_keep_array_structure() {
    let files = generate(
        &support::optional_type_schema(),
        &config(UiWorkspaceMode::Lite),
    )
    .expect("generate");
    let pages = at(&files, "ui/src/generated/page-props/pages.ts");

    let expected = r#"// @generated by beuvy-codegen
// Do not edit by hand.

// ui/pages/demo.vue
export interface DemoPageProps {
  flag?: boolean;
  items?: Array<{ text: string }>;
  settings?: { enabled: boolean };
  rows: Array<{ cell: string } | undefined>;
  nested: Array<string | undefined>;
  union_optional?: string[];
}

"#;
    assert_eq!(pages, expected);

    let domain = at(&files, "ui/src/generated/ui-actions/demo.ts");
    assert!(domain.contains(
        "export function demoRun(maybe: number | undefined, tags: string[] | undefined): UiAction {"
    ));
}

fn repo_absolute_path() -> PathBuf {
    std::env::current_dir()
        .expect("current dir")
        .join("absolute-ui")
}

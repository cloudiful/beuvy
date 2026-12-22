//! Cross-game acceptance for the public `beuvy-codegen` contract.
//!
//! The schema and page below deliberately share no vocabulary with any adapter
//! (GPMO included): the generator must work for any game that describes its UI
//! with `UiSchema`. This is an independent public-crate contract test; the
//! Bevy parser side of the same pipeline is exercised by
//! `examples/codegen_minimal.rs`, which owns the `.vue` fixture and consumes it
//! through `beuvy::parse_declarative_ui_asset`. `beuvy-codegen` itself stays
//! runtime-free, so it never links the parser.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use beuvy_codegen::{
    GeneratedFiles, GeneratorConfig, ToolchainVersions, UiActionSpec, UiField, UiPageSpec,
    UiSchema, UiType, UiWorkspaceMode, generate, write_files,
};

/// A restricted-SFC page used as a style source for the generated workspace.
const LIBRARY_PAGE: &str = r#"<template>
  <div class="w-full h-full flex-col">
    <h1 class="text-title">{{ heading }}</h1>
    <button @click="librarySearch('rust')">Search</button>
    <button @click="librarySelect(0)">Select</button>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { LibraryPageProps } from "@/generated/page-props";

defineProps<LibraryPageProps>();

let tab = "all";
const heading = computed(() => tab);
</script>

<style>
@utility cross-game-card {
  @apply flex;
}
</style>
"#;

const THEME: &str = "@utility cross-game-shell {\n  @apply flex;\n}\n";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn schema() -> UiSchema {
    UiSchema {
        actions: vec![
            UiActionSpec {
                id: "library.search".to_string(),
                domain: "Library".to_string(),
                ts_name: "librarySearch".to_string(),
                params: vec![UiField {
                    name: "query".to_string(),
                    ty: UiType::String,
                }],
            },
            UiActionSpec {
                id: "library.select".to_string(),
                domain: "Library".to_string(),
                ts_name: "librarySelect".to_string(),
                params: vec![UiField {
                    name: "index".to_string(),
                    ty: UiType::Number,
                }],
            },
            UiActionSpec {
                id: "reader.bookmark".to_string(),
                domain: "Reader".to_string(),
                ts_name: "readerBookmark".to_string(),
                params: vec![
                    UiField {
                        name: "page".to_string(),
                        ty: UiType::Number,
                    },
                    UiField {
                        name: "draft".to_string(),
                        ty: UiType::Boolean,
                    },
                ],
            },
        ],
        pages: vec![
            UiPageSpec {
                interface_name: "LibraryPageProps".to_string(),
                asset_path: "ui/pages/library.vue".to_string(),
                props: UiType::Object(vec![
                    UiField {
                        name: "title".to_string(),
                        ty: UiType::String,
                    },
                    UiField {
                        name: "entries".to_string(),
                        ty: UiType::Array(Box::new(UiType::Object(vec![
                            UiField {
                                name: "label".to_string(),
                                ty: UiType::String,
                            },
                            UiField {
                                name: "active".to_string(),
                                ty: UiType::Boolean,
                            },
                        ]))),
                    },
                ]),
            },
            UiPageSpec {
                interface_name: "ReaderPageProps".to_string(),
                asset_path: "ui/pages/reader/index.vue".to_string(),
                props: UiType::Object(vec![
                    UiField {
                        name: "title".to_string(),
                        ty: UiType::String,
                    },
                    UiField {
                        name: "progress".to_string(),
                        ty: UiType::Number,
                    },
                    UiField {
                        name: "tags".to_string(),
                        ty: UiType::Array(Box::new(UiType::String)),
                    },
                ]),
            },
        ],
    }
}

fn config(mode: UiWorkspaceMode) -> GeneratorConfig {
    GeneratorConfig {
        ui_root: PathBuf::from("ui"),
        mode,
        generated_dir: PathBuf::from("ui/src/generated"),
        package_name: "@cross-game/ui".to_string(),
        generate_command: "cargo run --bin generate-ui --".to_string(),
        toolchain: ToolchainVersions::default(),
    }
}

fn at<'a>(files: &'a GeneratedFiles, path: &str) -> &'a str {
    files
        .files
        .get(Path::new(path))
        .unwrap_or_else(|| panic!("missing generated file `{path}`"))
        .as_str()
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "beuvy-codegen-{label}-{}-{counter}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn minimal_schema_generates_a_consumable_workspace() {
    let repo_root = unique_temp_dir("cross-game");
    std::fs::create_dir_all(repo_root.join("ui/pages")).expect("create pages dir");
    std::fs::create_dir_all(repo_root.join("ui/styles")).expect("create styles dir");
    std::fs::write(repo_root.join("ui/pages/library.vue"), LIBRARY_PAGE).expect("write page");
    std::fs::write(repo_root.join("ui/styles/theme.css"), THEME).expect("write theme");

    let previous = std::env::current_dir().expect("current dir");
    std::env::set_current_dir(&repo_root).expect("enter temp repo");

    let lite = generate(&schema(), &config(UiWorkspaceMode::Lite)).expect("lite generate");
    let full = generate(&schema(), &config(UiWorkspaceMode::Full)).expect("full generate");

    // Lite maps `vue` to the local shim; full installs the real package.
    assert!(
        lite.files
            .contains_key(Path::new("ui/src/shims/vue-lite.ts"))
    );
    assert!(at(&lite, "ui/src/shims/vue-lite.ts").contains("export function computed"));
    assert!(at(&lite, "ui/tsconfig.json").contains("\"vue\": [\"./src/shims/vue-lite.ts\"]"));
    assert!(!at(&lite, "ui/package.json").contains("\"vue\": \"^3.5.42\""));

    assert!(
        !full
            .files
            .contains_key(Path::new("ui/src/shims/vue-lite.ts"))
    );
    assert!(at(&full, "ui/tsconfig.json").contains("\"types\": [\"vue\"]"));
    assert!(at(&full, "ui/package.json").contains("\"vue\": \"^3.5.42\""));

    // Both modes keep paths repository-relative with no `baseUrl`.
    for files in [&lite, &full] {
        let tsconfig = at(files, "ui/tsconfig.json");
        assert!(!tsconfig.contains("baseUrl"));
        assert!(tsconfig.contains("\"@/*\": [\"./src/*\"]"));
        assert!(at(files, "ui/package.json").contains("\"@chatium/vue-ts-mapper-rs\": \"0.2.7\""));
        assert!(at(files, "ui/package.json").contains("\"typescript\": \"^7.1.2\""));
        assert!(
            at(files, "ui/package.json")
                .contains("\"typecheck\": \"bun check --runExternalCode --no-script\"")
        );
        assert!(
            !files
                .files
                .contains_key(Path::new("ui/scripts/require-node.js"))
        );
        assert!(
            files
                .stale_files
                .contains(&PathBuf::from("ui/scripts/require-node.js"))
        );
        assert!(at(files, "ui/tsconfig.json").contains("\"contentMappers\": ["));
    }

    // Action TypeScript: union, per-domain helpers, globals, barrel.
    let types = at(&lite, "ui/src/generated/ui-actions/types.ts");
    assert!(types.contains("  | \"library.search\""));
    assert!(types.contains("  | \"library.select\""));
    assert!(types.contains("  | \"reader.bookmark\""));
    assert!(
        at(&lite, "ui/src/generated/ui-actions/library.ts")
            .contains("export function librarySearch(query: string): UiAction {")
    );
    assert!(
        at(&lite, "ui/src/generated/ui-actions/reader.ts")
            .contains("export function readerBookmark(page: number, draft: boolean): UiAction {")
    );
    assert!(
        at(&lite, "ui/src/generated/ui-actions/globals.d.ts")
            .contains("const librarySearch: typeof __librarySearch;")
    );
    let action_index = at(&lite, "ui/src/generated/ui-actions/index.ts");
    assert!(action_index.contains("export * from \"./library\";"));
    assert!(action_index.contains("export * from \"./reader\";"));

    // Page props: named interfaces matching the schema, plus the barrel.
    let pages = at(&lite, "ui/src/generated/page-props/pages.ts");
    assert!(pages.contains("// ui/pages/library.vue"));
    assert!(pages.contains("export interface LibraryPageProps {"));
    assert!(pages.contains("  entries: Array<{ label: string; active: boolean }>;"));
    assert!(pages.contains("export interface ReaderPageProps {"));
    assert!(pages.contains("  tags: string[];"));
    assert!(
        at(&lite, "ui/src/generated/page-props/index.ts").contains("export * from \"./pages\";")
    );

    // The generated workspace carries the page style into `styles.css`.
    assert!(lite.files.contains_key(Path::new("ui/styles.css")));
    assert!(at(&lite, "ui/styles.css").contains("@utility cross-game-card"));

    // Generation is deterministic across runs.
    assert_eq!(
        lite,
        generate(&schema(), &config(UiWorkspaceMode::Lite)).unwrap()
    );
    assert_eq!(
        full,
        generate(&schema(), &config(UiWorkspaceMode::Full)).unwrap()
    );

    // Writing twice produces byte-identical output.
    write_files(Path::new("."), &lite).expect("first write");
    let first = std::fs::read_to_string("ui/package.json").expect("read package.json");
    write_files(Path::new("."), &lite).expect("second write");
    let second = std::fs::read_to_string("ui/package.json").expect("read package.json");
    assert_eq!(first, second);
    assert!(Path::new("ui/src/generated/ui-actions/library.ts").is_file());

    std::env::set_current_dir(previous).expect("restore current dir");
    let _ = std::fs::remove_dir_all(&repo_root);
}

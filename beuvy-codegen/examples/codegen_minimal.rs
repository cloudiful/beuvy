//! Minimal, game-independent Beuvy codegen example.
//!
//! The pipeline shown here is the one a game wires up:
//!
//! 1. describe pages and actions with a Rust [`UiSchema`];
//! 2. render the TypeScript workspace with [`beuvy_codegen::generate`] and
//!    write it with [`beuvy_codegen::write_files`];
//! 3. ship the matching `.vue` page, which Beuvy's parser consumes at runtime;
//! 4. keep `set_action_resolver` / `set_ref_resolver` owned by the game.
//!
//! The generated output is checked in under `examples/codegen_minimal/` so it
//! can be reviewed and typechecked with `bun run typecheck`. Refresh it with
//! `cargo run --example codegen_minimal -- --write-fixture`, which works in
//! Bash, PowerShell, and `cmd`; `BEUVY_CODEGEN_WRITE_FIXTURE=1` remains a
//! compatible opt-in for the same refresh.

use std::path::{Path, PathBuf};

use beuvy::{
    DeclarativeActionSpec, parse_declarative_ui_asset, set_action_resolver, set_ref_resolver,
};
use beuvy_codegen::{
    CodegenError, GeneratedFiles, GeneratorConfig, ToolchainVersions, UiActionSpec, UiField,
    UiPageSpec, UiSchema, UiType, UiWorkspaceMode, generate, write_files,
};
use bevy::prelude::{Commands, Entity};

#[path = "codegen_minimal_cli.rs"]
mod cli;

/// Root of the checked-in workspace fixture, relative to the Bevy repository.
pub const FIXTURE_ROOT: &str = "examples/codegen_minimal";
const HOME_PAGE_PATH: &str = "examples/codegen_minimal/pages/home.vue";
const INVENTORY_PAGE_PATH: &str = "examples/codegen_minimal/pages/inventory/index.vue";

const HOME_PAGE: &str = include_str!("codegen_minimal/pages/home.vue");
const INVENTORY_PAGE: &str = include_str!("codegen_minimal/pages/inventory/index.vue");

/// Two pages and three actions, all game-neutral.
pub fn minimal_schema() -> UiSchema {
    UiSchema {
        actions: vec![
            UiActionSpec {
                id: "demo.refresh".to_string(),
                domain: "Demo".to_string(),
                ts_name: "demoRefresh".to_string(),
                params: vec![],
            },
            UiActionSpec {
                id: "demo.select_tab".to_string(),
                domain: "Demo".to_string(),
                ts_name: "demoSelectTab".to_string(),
                params: vec![UiField {
                    name: "tab".to_string(),
                    ty: UiType::LiteralUnion(vec!["home".to_string(), "inventory".to_string()]),
                }],
            },
            UiActionSpec {
                id: "inventory.open".to_string(),
                domain: "Inventory".to_string(),
                ts_name: "inventoryOpen".to_string(),
                params: vec![UiField {
                    name: "index".to_string(),
                    ty: UiType::Number,
                }],
            },
        ],
        pages: vec![
            UiPageSpec {
                interface_name: "HomePageProps".to_string(),
                asset_path: HOME_PAGE_PATH.to_string(),
                props: UiType::Object(vec![
                    UiField {
                        name: "title".to_string(),
                        ty: UiType::String,
                    },
                    UiField {
                        name: "count".to_string(),
                        ty: UiType::Number,
                    },
                ]),
            },
            UiPageSpec {
                interface_name: "InventoryPageProps".to_string(),
                asset_path: INVENTORY_PAGE_PATH.to_string(),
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
        ],
    }
}

/// Generator inputs for a workspace rooted at a relative `ui` directory.
pub fn minimal_config(ui_root: PathBuf, mode: UiWorkspaceMode) -> GeneratorConfig {
    GeneratorConfig {
        generated_dir: ui_root.join("src/generated"),
        ui_root,
        mode,
        package_name: "@example/ui".to_string(),
        generate_command: "cargo run --example codegen_minimal -- --write-fixture".to_string(),
        toolchain: ToolchainVersions::default(),
    }
}

/// Registers the game-owned action and ref resolvers used by the toy pages.
pub fn install_resolvers() {
    set_action_resolver(|name| match name {
        "demoRefresh" => Some(declarative_action("demo.refresh", &[])),
        "demoSelectTab" => Some(declarative_action("demo.select_tab", &["tab"])),
        "inventoryOpen" => Some(declarative_action("inventory.open", &["index"])),
        _ => None,
    });
    set_ref_resolver(|_commands: &mut Commands, _entity: Entity, _ref_id: &str| {});
}

fn declarative_action(
    action_id: &'static str,
    param_names: &[&'static str],
) -> DeclarativeActionSpec {
    DeclarativeActionSpec {
        action_id,
        param_names: param_names.to_vec(),
    }
}

/// Seeds the toy pages and renders the workspace under `repo_root`.
pub fn generate_minimal_workspace(
    repo_root: &Path,
    mode: UiWorkspaceMode,
) -> Result<GeneratedFiles, CodegenError> {
    write_file(&repo_root.join(HOME_PAGE_PATH), HOME_PAGE)?;
    write_file(&repo_root.join(INVENTORY_PAGE_PATH), INVENTORY_PAGE)?;
    with_workspace_root(repo_root, |repo_root| {
        let files = generate(
            &minimal_schema(),
            &minimal_config(PathBuf::from(FIXTURE_ROOT), mode),
        )?;
        write_files(repo_root, &files)?;
        Ok(files)
    })
}

/// Refreshes the checked-in fixture from the current generator output.
pub fn write_minimal_fixture(
    repo_root: &Path,
    ui_root: &Path,
    mode: UiWorkspaceMode,
) -> Result<GeneratedFiles, CodegenError> {
    let ui_root = ui_root.to_path_buf();
    with_workspace_root(repo_root, move |repo_root| {
        let files = generate(&minimal_schema(), &minimal_config(ui_root, mode))?;
        write_files(repo_root, &files)?;
        Ok(files)
    })
}

/// Runs `run` with the process working directory set to `repo_root`.
///
/// `beuvy-codegen` resolves `ui_root` and style sources relative to the current
/// directory, so the example drives generation from the repository root.
fn with_workspace_root<T>(
    repo_root: &Path,
    run: impl FnOnce(&Path) -> Result<T, CodegenError>,
) -> Result<T, CodegenError> {
    let previous = std::env::current_dir().map_err(|source| CodegenError::Io {
        path: PathBuf::from("."),
        source,
    })?;
    std::env::set_current_dir(repo_root).map_err(|source| CodegenError::Io {
        path: repo_root.to_path_buf(),
        source,
    })?;
    let result = run(repo_root);
    let _ = std::env::set_current_dir(previous);
    result
}

fn write_file(path: &Path, contents: &str) -> Result<(), CodegenError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| CodegenError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(path, contents).map_err(|source| CodegenError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn main() {
    let options = cli::parse_options(std::env::args().skip(1)).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });

    let repo_root = std::env::temp_dir().join("beuvy-codegen-minimal");
    let _ = std::fs::remove_dir_all(&repo_root);
    let files = generate_minimal_workspace(&repo_root, options.mode).expect("generate");
    install_resolvers();
    let asset = parse_declarative_ui_asset(HOME_PAGE).expect("minimal page should parse");

    let schema = minimal_schema();
    println!(
        "beuvy-codegen: {} file(s) under {}",
        files.files.len(),
        repo_root.display()
    );
    println!(
        "schema: {} page(s), {} action(s); root state bindings: {}",
        schema.pages.len(),
        schema.actions.len(),
        asset.root_state.len()
    );

    if options.write_fixture || std::env::var_os("BEUVY_CODEGEN_WRITE_FIXTURE").is_some() {
        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let written = write_minimal_fixture(&workspace, &options.ui_root, options.mode)
            .expect("write fixture");
        println!(
            "beuvy-codegen: refreshed {} fixture file(s) under {}",
            written.files.len(),
            workspace.join(&options.ui_root).display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// `generate` resolves style inputs through the process working directory.
    static CWD_LOCK: Mutex<()> = Mutex::new(());

    fn lock_cwd() -> std::sync::MutexGuard<'static, ()> {
        CWD_LOCK.lock().unwrap_or_else(|error| error.into_inner())
    }

    #[test]
    fn schema_drives_types_and_page_parses() {
        let _guard = lock_cwd();
        install_resolvers();

        let schema = minimal_schema();
        assert_eq!(schema.pages.len(), 2);
        assert_eq!(schema.actions.len(), 3);

        let repo_root =
            std::env::temp_dir().join(format!("beuvy-codegen-minimal-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo_root);
        let files =
            generate_minimal_workspace(&repo_root, UiWorkspaceMode::Lite).expect("generate");

        let pages = files
            .files
            .get(Path::new(
                "examples/codegen_minimal/src/generated/page-props/pages.ts",
            ))
            .expect("pages.ts");
        assert!(pages.contains("export interface HomePageProps"));
        assert!(pages.contains("export interface InventoryPageProps"));

        let demo = files
            .files
            .get(Path::new(
                "examples/codegen_minimal/src/generated/ui-actions/demo.ts",
            ))
            .expect("demo.ts");
        assert!(demo.contains("export function demoRefresh()"));
        assert!(demo.contains("export function demoSelectTab(tab: \"home\" | \"inventory\")"));
        assert!(
            files
                .files
                .contains_key(Path::new("examples/codegen_minimal/styles.css"))
        );

        let asset = parse_declarative_ui_asset(HOME_PAGE).expect("page parses");
        assert!(matches!(
            asset.root,
            beuvy::DeclarativeUiNode::Container { .. }
        ));

        let inventory = parse_declarative_ui_asset(INVENTORY_PAGE).expect("inventory page parses");
        assert!(matches!(
            inventory.root,
            beuvy::DeclarativeUiNode::Container { .. }
        ));
        assert_eq!(inventory.root_computed[0].name, "heading");

        let _ = std::fs::remove_dir_all(&repo_root);
    }

    #[test]
    fn checked_in_fixture_matches_generated_output() {
        let _guard = lock_cwd();
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));

        for source in [
            HOME_PAGE_PATH,
            INVENTORY_PAGE_PATH,
            "examples/codegen_minimal/styles/theme.css",
        ] {
            assert!(
                workspace.join(source).is_file(),
                "fixture source `{source}` is missing"
            );
        }

        let generated = with_workspace_root(workspace, |_| {
            generate(
                &minimal_schema(),
                &minimal_config(PathBuf::from(FIXTURE_ROOT), UiWorkspaceMode::Lite),
            )
        })
        .expect("generate fixture");

        for (relative, expected) in &generated.files {
            let path = workspace.join(relative);
            let actual = std::fs::read_to_string(&path).unwrap_or_else(|error| {
                panic!("fixture file {} is missing: {error}", path.display())
            });
            assert_eq!(
                &actual,
                expected,
                "fixture file {} is stale; rerun with --write-fixture",
                relative.display()
            );
        }
    }

    #[test]
    fn fixture_refresh_path_writes_checked_in_bytes() {
        let _guard = lock_cwd();
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));

        let repo_root = std::env::temp_dir().join(format!(
            "beuvy-codegen-minimal-refresh-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&repo_root);
        write_file(&repo_root.join(HOME_PAGE_PATH), HOME_PAGE).expect("seed home page");
        write_file(&repo_root.join(INVENTORY_PAGE_PATH), INVENTORY_PAGE)
            .expect("seed inventory page");
        let theme =
            std::fs::read_to_string(workspace.join("examples/codegen_minimal/styles/theme.css"))
                .expect("read theme source");
        write_file(
            &repo_root.join("examples/codegen_minimal/styles/theme.css"),
            &theme,
        )
        .expect("seed theme source");

        let written =
            write_minimal_fixture(&repo_root, Path::new(FIXTURE_ROOT), UiWorkspaceMode::Lite)
                .expect("refresh fixture");
        assert!(!written.files.is_empty(), "refresh wrote no files");

        for relative in written.files.keys() {
            let actual =
                std::fs::read_to_string(repo_root.join(relative)).unwrap_or_else(|error| {
                    panic!("refreshed file {} missing: {error}", relative.display())
                });
            let expected =
                std::fs::read_to_string(workspace.join(relative)).unwrap_or_else(|error| {
                    panic!("checked-in fixture {} missing: {error}", relative.display())
                });
            assert_eq!(
                actual,
                expected,
                "refreshed {} differs from the checked-in fixture",
                relative.display()
            );
        }

        let _ = std::fs::remove_dir_all(&repo_root);
    }
}

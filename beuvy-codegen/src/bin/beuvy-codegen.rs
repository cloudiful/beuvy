//! Command-line scaffolding for game-independent Beuvy UI workspaces.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use beuvy_codegen::{
    CodegenError, GeneratedFiles, GeneratorConfig, ToolchainVersions, UiSchema, UiWorkspaceMode,
    generate, write_files,
};

const USAGE: &str = "usage: beuvy-codegen init --ui-root <relative-path> [--mode <lite|full|tsx>]";
const SCAFFOLD_PACKAGE_NAME: &str = "beuvy-ui";
const SCAFFOLD_GENERATE_COMMAND: &str = "beuvy-codegen init";

#[derive(Debug, PartialEq, Eq)]
struct InitArgs {
    ui_root: PathBuf,
    mode: UiWorkspaceMode,
}

#[derive(Debug, PartialEq, Eq)]
enum CliError {
    Help,
    Message(String),
}

impl std::fmt::Display for CliError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Help => formatter.write_str(USAGE),
            Self::Message(message) => formatter.write_str(message),
        }
    }
}

impl From<CodegenError> for CliError {
    fn from(error: CodegenError) -> Self {
        Self::Message(error.to_string())
    }
}

fn parse_args(args: &[String]) -> Result<InitArgs, CliError> {
    let mut args = args.iter();
    match args.next().map(String::as_str) {
        Some("init") => {}
        Some("-h" | "--help") | None => return Err(CliError::Help),
        Some(other) => {
            return Err(CliError::Message(format!(
                "unknown command `{other}`\n{USAGE}"
            )));
        }
    }

    let mut ui_root = None;
    let mut mode = UiWorkspaceMode::default();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "-h" | "--help" => return Err(CliError::Help),
            "--ui-root" => {
                let value = args
                    .next()
                    .ok_or_else(|| CliError::Message("--ui-root requires a value".to_string()))?;
                if ui_root.replace(PathBuf::from(value)).is_some() {
                    return Err(CliError::Message(
                        "--ui-root given more than once".to_string(),
                    ));
                }
            }
            "--mode" => {
                let value = args
                    .next()
                    .ok_or_else(|| CliError::Message("--mode requires a value".to_string()))?;
                mode = match value.as_str() {
                    "lite" => UiWorkspaceMode::Lite,
                    "full" => UiWorkspaceMode::Full,
                    "tsx" => UiWorkspaceMode::Tsx,
                    other => {
                        return Err(CliError::Message(format!(
                            "unknown mode `{other}`; expected `lite`, `full` or `tsx`"
                        )));
                    }
                };
            }
            other => {
                return Err(CliError::Message(format!(
                    "unexpected argument `{other}`\n{USAGE}"
                )));
            }
        }
    }

    let ui_root =
        ui_root.ok_or_else(|| CliError::Message(format!("missing --ui-root\n{USAGE}")))?;
    Ok(InitArgs { ui_root, mode })
}

fn scaffold_config(args: &InitArgs) -> GeneratorConfig {
    GeneratorConfig {
        ui_root: args.ui_root.clone(),
        mode: args.mode,
        generated_dir: args.ui_root.join("src/generated"),
        package_name: SCAFFOLD_PACKAGE_NAME.to_string(),
        generate_command: SCAFFOLD_GENERATE_COMMAND.to_string(),
        toolchain: ToolchainVersions::default(),
    }
}

/// Builds the skeleton in memory and writes it under `repo_root`.
///
/// The scaffold uses an empty [`UiSchema`], so it stays free of game concepts;
/// games replace the generated types by pointing their own generator at the
/// same `ui_root`.
fn init_workspace(args: &InitArgs, repo_root: &Path) -> Result<GeneratedFiles, CodegenError> {
    let files = generate(&UiSchema::default(), &scaffold_config(args))?;
    write_files(repo_root, &files)?;
    Ok(files)
}

fn run(args: &[String]) -> Result<(), CliError> {
    let init = parse_args(args)?;
    let repo_root = std::env::current_dir()
        .map_err(|error| CliError::Message(format!("cannot resolve current directory: {error}")))?;
    let files = init_workspace(&init, &repo_root)?;
    println!(
        "beuvy-codegen: scaffolded {} file(s) under {}",
        files.files.len(),
        repo_root.join(&init.ui_root).display()
    );
    Ok(())
}

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("beuvy-codegen: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    const HOME_VUE: &str = include_str!("../../tests/fixtures/minimal_ui/home.vue");
    const SETTINGS_VUE: &str = include_str!("../../tests/fixtures/minimal_ui/settings.vue");
    const THEME_CSS: &str = include_str!("../../tests/fixtures/minimal_ui/styles/theme.css");

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn unique_temp_dir(label: &str) -> PathBuf {
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "beuvy-codegen-cli-{label}-{}-{counter}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn seed_ui(repo_root: &Path) {
        let ui = repo_root.join("ui");
        fs::create_dir_all(ui.join("styles")).expect("create ui/styles");
        fs::write(ui.join("home.vue"), HOME_VUE).expect("write home.vue");
        fs::write(ui.join("settings.vue"), SETTINGS_VUE).expect("write settings.vue");
        fs::write(ui.join("styles/theme.css"), THEME_CSS).expect("write theme.css");
    }

    #[test]
    fn parses_init_defaults_and_full_mode() {
        let lite = parse_args(&args(&["init", "--ui-root", "ui"])).expect("lite parse");
        assert_eq!(lite.ui_root, PathBuf::from("ui"));
        assert_eq!(lite.mode, UiWorkspaceMode::Lite);

        let full =
            parse_args(&args(&["init", "--ui-root", "web", "--mode", "full"])).expect("full parse");
        assert_eq!(full.ui_root, PathBuf::from("web"));
        assert_eq!(full.mode, UiWorkspaceMode::Full);
    }

    #[test]
    fn rejects_bad_invocations() {
        assert!(parse_args(&args(&["init", "--mode", "lite"])).is_err());
        assert!(parse_args(&args(&["init", "--ui-root", "ui", "--mode", "turbo"])).is_err());
        assert!(parse_args(&args(&["build"])).is_err());
        assert!(parse_args(&args(&["init", "--ui-root", "ui", "--ui-root", "other"])).is_err());
    }

    #[test]
    fn scaffolds_workspace_and_keeps_game_sources() {
        let repo_root = unique_temp_dir("init");
        seed_ui(&repo_root);
        let init =
            parse_args(&args(&["init", "--ui-root", "ui", "--mode", "lite"])).expect("parse");
        init_workspace(&init, &repo_root).expect("init");

        for path in [
            "ui/package.json",
            "ui/tsconfig.json",
            "ui/src/env.d.ts",
            "ui/src/index.ts",
            "ui/src/shims/vue-lite.ts",
            "ui/src/generated/ui-actions/types.ts",
            "ui/src/generated/page-props/pages.ts",
        ] {
            assert!(
                repo_root.join(path).is_file(),
                "missing scaffold file {path}"
            );
        }
        assert!(
            !repo_root.join("ui/scripts/require-node.js").exists(),
            "scaffold must not generate the obsolete Node preflight"
        );
        assert_eq!(
            fs::read_to_string(repo_root.join("ui/home.vue")).expect("read home.vue"),
            HOME_VUE
        );
        assert_eq!(
            fs::read_to_string(repo_root.join("ui/settings.vue")).expect("read settings.vue"),
            SETTINGS_VUE
        );

        let tsconfig = fs::read_to_string(repo_root.join("ui/tsconfig.json")).unwrap();
        assert!(tsconfig.contains("\"skipLibCheck\": true,"));
        let pages =
            fs::read_to_string(repo_root.join("ui/src/generated/page-props/pages.ts")).unwrap();
        assert!(pages.contains("export {};"));

        let _ = fs::remove_dir_all(&repo_root);
    }

    #[test]
    fn repeated_init_has_no_content_diff() {
        let repo_root = unique_temp_dir("idempotent");
        seed_ui(&repo_root);
        let init =
            parse_args(&args(&["init", "--ui-root", "ui", "--mode", "full"])).expect("parse");

        init_workspace(&init, &repo_root).expect("first init");
        let mut first = BTreeMap::new();
        for path in [
            "ui/package.json",
            "ui/tsconfig.json",
            "ui/src/generated/ui-actions/types.ts",
            "ui/src/generated/page-props/pages.ts",
        ] {
            first.insert(
                path,
                fs::read_to_string(repo_root.join(path)).expect("read first"),
            );
        }
        init_workspace(&init, &repo_root).expect("second init");
        for (path, contents) in first {
            assert_eq!(
                fs::read_to_string(repo_root.join(path)).expect("read second"),
                contents,
                "{path} changed between init runs"
            );
        }

        let _ = fs::remove_dir_all(&repo_root);
    }

    #[test]
    fn rejects_unsafe_ui_roots() {
        let repo_root = unique_temp_dir("unsafe");
        let absolute = repo_root.join("ui").to_string_lossy().into_owned();
        for (root, expected) in [
            (absolute, "must be relative"),
            ("../outside".to_string(), "must stay inside"),
            ("ui/node_modules/frontend".to_string(), "node_modules"),
        ] {
            let init =
                parse_args(&args(&["init", "--ui-root", &root, "--mode", "lite"])).expect("parse");
            let error = init_workspace(&init, &repo_root).expect_err("unsafe root");
            assert!(
                error.to_string().contains(expected),
                "error `{error}` should mention `{expected}`"
            );
        }
        let _ = fs::remove_dir_all(&repo_root);
    }
}

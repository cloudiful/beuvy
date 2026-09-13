//! Cross-shell argument parsing for the `codegen_minimal` example.
//!
//! The generated `generate:ui*` scripts call the example with
//! `--write-fixture`, `--mode`, and `--ui-root`; keeping the parser in its own
//! module lets the main example stay focused on the codegen pipeline.

use std::path::PathBuf;

use beuvy_codegen::UiWorkspaceMode;

pub(crate) const USAGE: &str = "usage: cargo run --example codegen_minimal -- [--write-fixture] [--mode <lite|full>] [--ui-root <relative-path>]";

/// Command-line options for the example, independent of the shell that runs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CliOptions {
    /// Refresh the checked-in fixture instead of only building a temp workspace.
    pub(crate) write_fixture: bool,
    /// Workspace mode used when refreshing the fixture.
    pub(crate) mode: UiWorkspaceMode,
    /// Fixture root, interpreted relative to the repository root.
    pub(crate) ui_root: PathBuf,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            write_fixture: false,
            mode: UiWorkspaceMode::Lite,
            ui_root: PathBuf::from(crate::FIXTURE_ROOT),
        }
    }
}

/// Parses `--write-fixture`, `--mode`, and `--ui-root`, rejecting anything else.
///
/// `beuvy-codegen` appends `--ui-root '<ui_root>'` with shell quoting, so the
/// value may still carry one layer of surrounding quotes on shells such as
/// `cmd` that do not strip them.
pub(crate) fn parse_options<I, S>(args: I) -> Result<CliOptions, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut options = CliOptions::default();
    let mut args = args.into_iter();
    while let Some(argument) = args.next() {
        match argument.as_ref() {
            "--write-fixture" => options.write_fixture = true,
            "--mode" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("--mode requires a value (lite or full)\n{USAGE}"))?;
                options.mode = match value.as_ref() {
                    "lite" => UiWorkspaceMode::Lite,
                    "full" => UiWorkspaceMode::Full,
                    other => return Err(format!("unsupported --mode `{other}`\n{USAGE}")),
                };
            }
            "--ui-root" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("--ui-root requires a value\n{USAGE}"))?;
                options.ui_root = PathBuf::from(unquote(value.as_ref()));
            }
            other => return Err(format!("unexpected argument `{other}`\n{USAGE}")),
        }
    }
    Ok(options)
}

/// Strips one layer of matching single or double quotes around `value`.
fn unquote(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2 {
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if (first == b'\'' && last == b'\'') || (first == b'"' && last == b'"') {
            return &value[1..value.len() - 1];
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_options_defaults_to_lite_fixture_without_writing() {
        let options = parse_options(Vec::<String>::new()).expect("defaults parse");
        assert!(!options.write_fixture);
        assert_eq!(options.mode, UiWorkspaceMode::Lite);
        assert_eq!(options.ui_root, PathBuf::from(crate::FIXTURE_ROOT));
    }

    #[test]
    fn parse_options_reads_generated_script_arguments() {
        let options = parse_options(
            [
                "--write-fixture",
                "--mode",
                "full",
                "--ui-root",
                "'examples/codegen_minimal'",
            ]
            .map(str::to_string),
        )
        .expect("generated script arguments parse");
        assert!(options.write_fixture);
        assert_eq!(options.mode, UiWorkspaceMode::Full);
        assert_eq!(options.ui_root, PathBuf::from(crate::FIXTURE_ROOT));
    }

    #[test]
    fn parse_options_rejects_unknown_arguments() {
        assert!(parse_options(["--nope".to_string()]).is_err());
        assert!(parse_options(["--write-fixture".to_string(), "--mode".to_string()]).is_err());
        assert!(
            parse_options(["--mode".to_string(), "bogus".to_string()]).is_err(),
            "unsupported modes must not be silently accepted"
        );
    }
}

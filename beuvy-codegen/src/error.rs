use std::ffi::OsStr;
use std::fmt;
use std::path::{Component, Path, PathBuf};

/// Structured failure for code generation and file materialization.
#[derive(Debug)]
pub enum CodegenError {
    /// A configured or output path was empty.
    EmptyPath { field: &'static str },
    /// A path that must stay repository-relative was absolute.
    AbsolutePath { field: &'static str, path: PathBuf },
    /// A path attempted to escape its root with `..`.
    ParentTraversal { field: &'static str, path: PathBuf },
    /// A path referenced `node_modules`.
    NodeModulesPath { field: &'static str, path: PathBuf },
    /// The schema could not be rendered.
    InvalidSchema { message: String },
    /// A style source could not be parsed.
    InvalidStyleSource { path: PathBuf, message: String },
    /// Reading or writing a file failed.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for CodegenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPath { field } => write!(formatter, "{field} must not be empty"),
            Self::AbsolutePath { field, path } => write!(
                formatter,
                "{field} must be relative to the repository root, got `{}`",
                path.display()
            ),
            Self::ParentTraversal { field, path } => write!(
                formatter,
                "{field} must stay inside the repository, got `{}`",
                path.display()
            ),
            Self::NodeModulesPath { field, path } => write!(
                formatter,
                "{field} must not live inside node_modules, got `{}`",
                path.display()
            ),
            Self::InvalidSchema { message } => write!(formatter, "invalid UI schema: {message}"),
            Self::InvalidStyleSource { path, message } => {
                write!(
                    formatter,
                    "invalid style source {}: {message}",
                    path.display()
                )
            }
            Self::Io { path, source } => {
                write!(formatter, "io error for {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for CodegenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Validates that `path` is a non-empty, repository-relative path that neither
/// traverses upward nor references `node_modules`.
pub(crate) fn validate_path(field: &'static str, path: &Path) -> Result<(), CodegenError> {
    if path.as_os_str().is_empty() {
        return Err(CodegenError::EmptyPath { field });
    }
    if path.is_absolute() {
        return Err(CodegenError::AbsolutePath {
            field,
            path: path.to_path_buf(),
        });
    }
    for component in path.components() {
        match component {
            Component::Normal(segment) => {
                if segment == OsStr::new("node_modules") {
                    return Err(CodegenError::NodeModulesPath {
                        field,
                        path: path.to_path_buf(),
                    });
                }
            }
            Component::ParentDir => {
                return Err(CodegenError::ParentTraversal {
                    field,
                    path: path.to_path_buf(),
                });
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(CodegenError::AbsolutePath {
                    field,
                    path: path.to_path_buf(),
                });
            }
            Component::CurDir => {}
        }
    }
    Ok(())
}

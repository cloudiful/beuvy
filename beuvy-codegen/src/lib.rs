//! Generic Vue-style SFC TypeScript code generation for Beuvy UI workspaces.
//!
//! The crate is transport-agnostic: a game describes its UI through [`UiSchema`]
//! and a [`GeneratorConfig`], calls [`generate`] to build the file contents in
//! memory, and [`write_files`] to materialize them under a repository root.

mod error;
mod native;
mod preflight;
mod schema;
mod styles;
mod typescript;
mod workspace;

pub use error::CodegenError;
pub use native::{generate_with_native_components, native_component_declarations};
pub use schema::{UiActionSpec, UiField, UiPageSpec, UiSchema, UiType};
pub use workspace::{
    GeneratedFiles, GeneratorConfig, ToolchainVersions, UiWorkspaceMode, generate, write_files,
};

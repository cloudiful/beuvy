//! Narrow artifact lifecycle for the visual smoke runner.
//!
//! Directory contract (foundation only):
//! - default `target/visual-smoke/current`
//! - custom `--artifact-dir` must stay inside `target/visual-smoke`
//! - remove exactly that directory at run start, then recreate it
//! - retain it on failure for AI/visual review, remove it on success
//! - bound total bytes (50 MB) and screenshot count so runs stay small
//! - always log the exact artifact paths so failures are actionable

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Root namespace for all visual artifacts. Cleanup never escapes it.
pub const ARTIFACT_ROOT: &str = "target/visual-smoke";

/// Default run directory. Success removes it; failure keeps it.
pub const DEFAULT_CURRENT_DIR: &str = "target/visual-smoke/current";
/// Total artifact budget for one run (matches issue guidance: 50 MB).
pub const MAX_ARTIFACT_BYTES: u64 = 50 * 1024 * 1024;
/// Upper bound on screenshots per run; foundation captures one.
pub const MAX_SCREENSHOTS: usize = 16;

/// Default artifact directory as configured path.
pub fn default_current_dir() -> PathBuf {
    PathBuf::from(DEFAULT_CURRENT_DIR)
}

/// Screenshot file for a scenario (e.g. `initial.png`).
pub fn screenshot_path(dir: &Path, scenario: &str) -> PathBuf {
    dir.join(format!("{scenario}.png"))
}

/// Single manifest file for the current run.
pub fn manifest_path(dir: &Path) -> PathBuf {
    dir.join("manifest.json")
}

/// Resolve CLI `--artifact-dir` to a safe directory inside the namespace.
/// `None` yields the default `target/visual-smoke/current`.
pub fn resolve_artifact_dir(raw: Option<&str>) -> Result<PathBuf, String> {
    let text = match raw {
        None => return Ok(default_current_dir()),
        Some(value) => value,
    };
    let candidate = PathBuf::from(text);
    validate_artifact_dir(&candidate).map_err(|error| {
        format!(
            "invalid --artifact-dir '{text}': {error} (must be target/visual-smoke/<name>, default {DEFAULT_CURRENT_DIR})"
        )
    })?;
    Ok(normalized_artifact_path(&candidate))
}

/// Reject anything outside `target/visual-smoke/<name>`.
/// Blocks absolute paths, `..` traversal, the root itself, and symlinks.
pub fn validate_artifact_dir(dir: &Path) -> io::Result<()> {
    if dir.as_os_str().is_empty() {
        return Err(invalid("artifact dir must not be empty"));
    }
    if dir.is_absolute() {
        return Err(invalid("absolute artifact dirs are forbidden"));
    }
    let mut normal: Vec<String> = Vec::new();
    for component in dir.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => {
                return Err(invalid("absolute artifact dirs are forbidden"));
            }
            Component::ParentDir => {
                return Err(invalid("'..' traversal is forbidden"));
            }
            Component::CurDir => {}
            Component::Normal(part) => normal.push(part.to_string_lossy().into_owned()),
        }
    }
    if normal.len() < 3 || format!("{}/{}", normal[0], normal[1]) != ARTIFACT_ROOT {
        return Err(invalid("artifact dir must be inside target/visual-smoke"));
    }
    // Any existing symlink on the effective path could escape the namespace.
    let mut prefix = PathBuf::new();
    for part in &normal {
        prefix.push(part);
        if let Ok(meta) = fs::symlink_metadata(&prefix)
            && meta.file_type().is_symlink()
        {
            return Err(invalid("symlink artifact dirs are forbidden"));
        }
    }
    Ok(())
}

/// Remove exactly `dir` if present, then recreate it. Never touches parents.
pub fn prepare_current_dir(dir: &Path) -> io::Result<()> {
    validate_artifact_dir(dir)?;
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir)
}

/// Remove the current run directory after a passing run.
pub fn cleanup_on_success(dir: &Path) -> io::Result<()> {
    validate_artifact_dir(dir)?;
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

/// Sum of file bytes under `dir` (recursive, best effort).
pub fn dir_size_bytes(dir: &Path) -> u64 {
    fn visit(path: &Path, total: &mut u64) {
        let Ok(entries) = fs::read_dir(path) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                visit(&path, total);
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                *total = total.saturating_add(meta.len());
            }
        }
    }
    let mut total = 0;
    if dir.exists() {
        visit(dir, &mut total);
    }
    total
}

/// Fail when the run exceeds the byte budget or screenshot count.
pub fn enforce_budget(dir: &Path, max_bytes: u64) -> io::Result<()> {
    let size = dir_size_bytes(dir);
    if size > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::QuotaExceeded,
            format!("visual artifacts {size} bytes exceed budget {max_bytes} bytes"),
        ));
    }
    let shots = fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "png"))
                .count()
        })
        .unwrap_or(0);
    if shots > MAX_SCREENSHOTS {
        return Err(io::Error::new(
            io::ErrorKind::QuotaExceeded,
            format!("visual screenshots {shots} exceed budget {MAX_SCREENSHOTS}"),
        ));
    }
    Ok(())
}

/// Minimal run result written for both pass and fail.
pub struct VisualManifest {
    pub scenario: String,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub image_width: u32,
    pub image_height: u32,
    pub screenshot_file: String,
    pub status: String,
    pub message: String,
}

impl VisualManifest {
    /// Render as a small JSON object without extra dependencies.
    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"scenario\": \"{}\",\n  \"viewport\": {{\"width\": {}, \"height\": {}}},\n  \"image\": {{\"width\": {}, \"height\": {}}},\n  \"screenshot\": \"{}\",\n  \"status\": \"{}\",\n  \"message\": \"{}\"\n}}\n",
            escape_json(&self.scenario),
            self.viewport_width,
            self.viewport_height,
            self.image_width,
            self.image_height,
            escape_json(&self.screenshot_file),
            escape_json(&self.status),
            escape_json(&self.message),
        )
    }
}

/// Write `manifest.json` and return its path.
pub fn write_manifest(dir: &Path, manifest: &VisualManifest) -> io::Result<PathBuf> {
    validate_artifact_dir(dir)?;
    let path = manifest_path(dir);
    fs::write(&path, manifest.to_json())?;
    Ok(path)
}

/// One-line summary with obvious paths for logs.
pub fn describe_paths(dir: &Path, screenshot: &Path, manifest: &Path) -> String {
    format!(
        "artifact_dir={} screenshot={} manifest={}",
        dir.display(),
        screenshot.display(),
        manifest.display()
    )
}

fn normalized_artifact_path(dir: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in dir.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => out.push(part),
            Component::Prefix(_) | Component::RootDir | Component::ParentDir => {}
        }
    }
    out
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn escape_json(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        PathBuf::from(ARTIFACT_ROOT).join(format!("test-{tag}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn prepare_creates_empty_dir_and_cleanup_removes_it() {
        let dir = unique_dir("prepare");
        prepare_current_dir(&dir).expect("prepare should succeed");
        assert!(dir.is_dir());
        fs::write(dir.join("probe.txt"), "x").expect("probe write");
        cleanup_on_success(&dir).expect("cleanup should succeed");
        assert!(!dir.exists());
    }

    #[test]
    fn manifest_round_trips_through_json() {
        let manifest = VisualManifest {
            scenario: "initial".to_string(),
            viewport_width: 1280,
            viewport_height: 860,
            image_width: 1280,
            image_height: 860,
            screenshot_file: "initial.png".to_string(),
            status: "pass".to_string(),
            message: "ok".to_string(),
        };
        let json = manifest.to_json();
        for needle in [
            "\"scenario\": \"initial\"",
            "\"width\": 1280",
            "\"screenshot\": \"initial.png\"",
            "\"status\": \"pass\"",
        ] {
            assert!(json.contains(needle), "json should contain {needle}");
        }
    }

    #[test]
    fn budget_rejects_oversized_artifacts() {
        let dir = unique_dir("budget");
        prepare_current_dir(&dir).expect("prepare should succeed");
        fs::write(dir.join("big.bin"), vec![7_u8; 16]).expect("fixture write");
        assert!(enforce_budget(&dir, 15).is_err());
        assert!(enforce_budget(&dir, 16).is_ok());
        cleanup_on_success(&dir).expect("cleanup should succeed");
    }

    #[test]
    fn screenshot_and_manifest_paths_are_stable() {
        let dir = PathBuf::from("target/visual-smoke/current");
        assert_eq!(
            screenshot_path(&dir, "initial"),
            PathBuf::from("target/visual-smoke/current/initial.png")
        );
        assert_eq!(
            manifest_path(&dir),
            PathBuf::from("target/visual-smoke/current/manifest.json")
        );
    }

    #[test]
    fn resolve_accepts_default_and_namespace_child() {
        assert_eq!(resolve_artifact_dir(None).expect("default"), default_current_dir());
        let child = "target/visual-smoke/test-child-ok";
        assert_eq!(
            resolve_artifact_dir(Some(child)).expect("child"),
            PathBuf::from(child)
        );
        assert_eq!(
            resolve_artifact_dir(Some("./target/visual-smoke/test-dot-ok")).expect("dot"),
            PathBuf::from(child.replace("test-child-ok", "test-dot-ok"))
        );
    }

    #[test]
    fn resolve_rejects_absolute_traversal_and_outside_paths() {
        for raw in [
            "",
            "/tmp/visual-smoke/current",
            "/absolute",
            "../outside",
            "target/visual-smoke/../other",
            "target/visual-smoke/current/../../etc",
            "screenshots",
            "./screenshots",
            "target/other",
            "target/visual-smoke",
            "target",
        ] {
            assert!(
                resolve_artifact_dir(Some(raw)).is_err(),
                "should reject '{raw}'"
            );
            assert!(
                validate_artifact_dir(Path::new(raw)).is_err(),
                "validate should reject '{raw}'"
            );
        }
        assert!(validate_artifact_dir(&default_current_dir()).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn prepare_rejects_symlink_escape() {
        use std::os::unix::fs::symlink;
        let outside = std::env::temp_dir().join(format!("beuvy-outside-{}", std::process::id()));
        fs::create_dir_all(&outside).expect("outside dir");
        let link = unique_dir("symlink");
        if link.exists() {
            fs::remove_file(&link).ok();
            fs::remove_dir_all(&link).ok();
        }
        if let Some(parent) = link.parent() {
            fs::create_dir_all(parent).expect("namespace root");
        }
        symlink(&outside, &link).expect("symlink fixture");
        assert!(validate_artifact_dir(&link).is_err());
        assert!(prepare_current_dir(&link).is_err());
        assert!(cleanup_on_success(&link).is_err());
        fs::remove_file(&link).expect("symlink cleanup");
        fs::remove_dir_all(&outside).ok();
    }
}

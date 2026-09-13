//! Bounds manifest for the visual smoke runner.
//!
//! Records scenario, logical/physical viewport, window scale factor, and
//! named entity bounds derived from [`ComputedNode`] + [`UiGlobalTransform`]
//! for the app root, date/time picker roots, triggers, panels, the date grid,
//! and any available day cells. JSON is hand-rolled so no new dependency is
//! needed; writing reuses the safe artifact directory in `capture`.

use bevy::prelude::*;
use bevy::ui::UiScale;
use bevy::window::PrimaryWindow;
use std::io;
use std::path::{Path, PathBuf};

/// Logical rectangle in UI pixels (`x`, `y`, `width`, `height`).
#[derive(Debug, Clone, Copy)]
pub struct LogicalBounds {
    /// Left edge in logical pixels.
    pub x: f32,
    /// Top edge in logical pixels.
    pub y: f32,
    /// Width in logical pixels.
    pub width: f32,
    /// Height in logical pixels.
    pub height: f32,
}

/// Derives logical bounds from layout outputs (mirrors popup math).
pub fn logical_bounds(computed: &ComputedNode, transform: &UiGlobalTransform) -> LogicalBounds {
    let (_, _, center) = transform.to_scale_angle_translation();
    let size = computed.size();
    let inverse = computed.inverse_scale_factor();
    let half = size * 0.5;
    let min = (center - half) * inverse;
    let logical = size * inverse;
    LogicalBounds {
        x: min.x,
        y: min.y,
        width: logical.x,
        height: logical.y,
    }
}

/// One named entity with optional layout bounds.
#[derive(Debug, Clone)]
pub struct EntityRecord {
    /// Stable key such as `date_trigger`.
    pub key: String,
    /// Whether the entity was found.
    pub found: bool,
    /// Entity bits for debugging (not stable across runs).
    pub entity: Option<u64>,
    /// Extra detail such as picker name, open flag, or display.
    pub detail: String,
    /// Logical bounds when layout data was available.
    pub logical: Option<LogicalBounds>,
    /// Physical size (`ComputedNode::size`) when available.
    pub physical: Option<[f32; 2]>,
}

/// One date-grid day cell with optional bounds.
#[derive(Debug, Clone)]
pub struct DateCellRecord {
    /// Monday-first cell index 0..42.
    pub cell: u8,
    /// Stable button name such as `trip-date_day_3`.
    pub name: String,
    /// Whether the cell entity was found.
    pub found: bool,
    /// Logical bounds when available.
    pub logical: Option<LogicalBounds>,
}

/// Builds an [`EntityRecord`] from optional layout components.
pub fn record_for(
    key: &str,
    entity: Option<Entity>,
    detail: impl Into<String>,
    computed: Option<&ComputedNode>,
    transform: Option<&UiGlobalTransform>,
) -> EntityRecord {
    let logical = computed
        .zip(transform)
        .map(|(computed, transform)| logical_bounds(computed, transform));
    let physical = computed.map(|computed| [computed.size().x, computed.size().y]);
    EntityRecord {
        key: key.to_string(),
        found: entity.is_some(),
        entity: entity.map(|entity| entity.to_bits()),
        detail: detail.into(),
        logical,
        physical,
    }
}

/// Rich run result written for both pass and fail.
#[derive(Debug, Clone)]
pub struct RichManifest {
    /// Scenario such as `initial`, `date-open`, or `time-open`.
    pub scenario: String,
    /// Logical viewport (`Window::size` or support constants fallback).
    pub viewport_logical: [u32; 2],
    /// Physical viewport (`Window::physical_size` or screenshot fallback).
    pub viewport_physical: [u32; 2],
    /// `Window::scale_factor` when a window was available.
    pub window_scale_factor: Option<f32>,
    /// `UiScale.0` when the resource was available.
    pub ui_scale: Option<f32>,
    /// Screenshot image size in pixels.
    pub image_size: [u32; 2],
    /// Screenshot file name such as `date-open.png`.
    pub screenshot_file: String,
    /// `pass` or `fail`.
    pub status: String,
    /// Human-readable reason plus artifact paths.
    pub message: String,
    /// Named bounds for root and picker entities.
    pub entities: Vec<EntityRecord>,
    /// Available date-grid day cells (may be empty before layout).
    pub date_cells: Vec<DateCellRecord>,
}

impl RichManifest {
    /// Renders valid structured JSON without extra dependencies.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\n");
        push_kv(&mut out, "scenario", &quoted(&self.scenario), true);
        out.push_str(&format!(
            "  \"viewport\": {{\"width\": {}, \"height\": {}, \"logical\": {{\"width\": {}, \"height\": {}}}, \"physical\": {{\"width\": {}, \"height\": {}}}}},\n",
            self.viewport_logical[0],
            self.viewport_logical[1],
            self.viewport_logical[0],
            self.viewport_logical[1],
            self.viewport_physical[0],
            self.viewport_physical[1],
        ));
        push_opt(&mut out, "window_scale_factor", self.window_scale_factor);
        push_opt(&mut out, "ui_scale", self.ui_scale);
        out.push_str(&format!(
            "  \"image\": {{\"width\": {}, \"height\": {}}},\n",
            self.image_size[0], self.image_size[1]
        ));
        push_kv(&mut out, "screenshot", &quoted(&self.screenshot_file), true);
        push_kv(&mut out, "status", &quoted(&self.status), true);
        push_kv(&mut out, "message", &quoted(&self.message), true);
        out.push_str("  \"entities\": {\n");
        for (index, entity) in self.entities.iter().enumerate() {
            let comma = if index + 1 == self.entities.len() {
                ""
            } else {
                ","
            };
            out.push_str(&format!(
                "    {}: {}{}\n",
                quoted(&entity.key),
                entity_json(entity),
                comma
            ));
        }
        out.push_str("  },\n");
        out.push_str("  \"date_cells\": [\n");
        for (index, cell) in self.date_cells.iter().enumerate() {
            let comma = if index + 1 == self.date_cells.len() {
                ""
            } else {
                ","
            };
            out.push_str(&format!("    {}{}\n", cell_json(cell), comma));
        }
        out.push_str("  ]\n}\n");
        out
    }
}

/// Writes `manifest.json` inside the safe artifact namespace.
pub fn write_rich_manifest(dir: &Path, manifest: &RichManifest) -> io::Result<PathBuf> {
    crate::capture::validate_artifact_dir(dir)?;
    let path = crate::capture::manifest_path(dir);
    std::fs::write(&path, manifest.to_json())?;
    Ok(path)
}

fn entity_json(entity: &EntityRecord) -> String {
    let bounds = entity.logical.map_or("null".to_string(), |bounds| {
        format!(
            "{{\"x\": {:.2}, \"y\": {:.2}, \"width\": {:.2}, \"height\": {:.2}}}",
            bounds.x, bounds.y, bounds.width, bounds.height
        )
    });
    let physical = entity.physical.map_or("null".to_string(), |size| {
        format!("{{\"width\": {:.2}, \"height\": {:.2}}}", size[0], size[1])
    });
    format!(
        "{{\"found\": {}, \"entity\": {}, \"detail\": {}, \"bounds_logical\": {}, \"bounds_physical\": {}}}",
        entity.found,
        entity
            .entity
            .map_or("null".to_string(), |bits| bits.to_string()),
        quoted(&entity.detail),
        bounds,
        physical
    )
}

fn cell_json(cell: &DateCellRecord) -> String {
    let bounds = cell.logical.map_or("null".to_string(), |bounds| {
        format!(
            "{{\"x\": {:.2}, \"y\": {:.2}, \"width\": {:.2}, \"height\": {:.2}}}",
            bounds.x, bounds.y, bounds.width, bounds.height
        )
    });
    format!(
        "{{\"cell\": {}, \"name\": {}, \"found\": {}, \"bounds_logical\": {}}}",
        cell.cell,
        quoted(&cell.name),
        cell.found,
        bounds
    )
}

fn push_kv(out: &mut String, key: &str, value: &str, comma: bool) {
    out.push_str(&format!(
        "  {}: {}{}\n",
        quoted(key),
        value,
        if comma { "," } else { "" }
    ));
}

fn push_opt(out: &mut String, key: &str, value: Option<f32>) {
    match value {
        Some(value) => out.push_str(&format!("  {}: {:.4},\n", quoted(key), value)),
        None => out.push_str(&format!("  {}: null,\n", quoted(key))),
    }
}

/// Logical/physical viewport plus optional scales with fixed fallback.
pub fn viewport_snapshot(
    windows: &Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<&UiScale>,
    fallback_image: Option<[u32; 2]>,
    fallback_logical: [u32; 2],
) -> ([u32; 2], [u32; 2], Option<f32>, Option<f32>) {
    if let Some(window) = windows.iter().next() {
        let logical = window.size();
        let physical = window.physical_size();
        return (
            [logical.x as u32, logical.y as u32],
            [physical.x, physical.y],
            Some(window.scale_factor()),
            ui_scale.map(|scale| scale.0),
        );
    }
    let physical = fallback_image.unwrap_or(fallback_logical);
    (
        fallback_logical,
        physical,
        None,
        ui_scale.map(|scale| scale.0),
    )
}

/// Fail manifest preserving scenario, viewport, scales, and artifact message.
pub fn fail_manifest(
    scenario: &str,
    viewport: ([u32; 2], [u32; 2], Option<f32>, Option<f32>),
    screenshot_file: String,
    message: String,
) -> RichManifest {
    RichManifest {
        scenario: scenario.to_string(),
        viewport_logical: viewport.0,
        viewport_physical: viewport.1,
        window_scale_factor: viewport.2,
        ui_scale: viewport.3,
        image_size: [0, 0],
        screenshot_file,
        status: "fail".to_string(),
        message,
        entities: Vec::new(),
        date_cells: Vec::new(),
    }
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", escape_json(value))
}

fn escape_json(value: &str) -> String {
    // Order matters: backslash first, then controls; keep in lockstep with runner_tests parser.
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace('\u{8}', "\\b")
        .replace('\u{c}', "\\f")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn computed(size: Vec2, inverse: f32) -> ComputedNode {
        ComputedNode {
            size,
            inverse_scale_factor: inverse,
            ..default()
        }
    }

    #[test]
    fn logical_bounds_scales_physical_to_logical() {
        let bounds = logical_bounds(
            &computed(Vec2::new(200.0, 100.0), 0.5),
            &UiGlobalTransform::from_translation(Vec2::new(100.0, 50.0)),
        );
        assert!((bounds.width - 100.0).abs() < 0.01);
        assert!((bounds.height - 50.0).abs() < 0.01);
        assert!((bounds.x - 0.0).abs() < 0.01);
        assert!((bounds.y - 0.0).abs() < 0.01);
    }

    #[test]
    fn rich_json_contains_viewport_entities_and_cells() {
        let manifest = RichManifest {
            scenario: "date-open".to_string(),
            viewport_logical: [1280, 860],
            viewport_physical: [2560, 1720],
            window_scale_factor: Some(2.0),
            ui_scale: Some(1.0),
            image_size: [2560, 1720],
            screenshot_file: "date-open.png".to_string(),
            status: "pass".to_string(),
            message: "ok".to_string(),
            entities: vec![EntityRecord {
                key: "date_trigger".to_string(),
                found: true,
                entity: Some(1),
                detail: "trip-date_trigger open=true".to_string(),
                logical: Some(LogicalBounds {
                    x: 8.0,
                    y: 8.0,
                    width: 160.0,
                    height: 32.0,
                }),
                physical: Some([320.0, 64.0]),
            }],
            date_cells: vec![DateCellRecord {
                cell: 3,
                name: "trip-date_day_3".to_string(),
                found: true,
                logical: None,
            }],
        };
        let json = manifest.to_json();
        for needle in [
            "\"scenario\": \"date-open\"",
            "\"logical\": {\"width\": 1280",
            "\"physical\": {\"width\": 2560",
            "\"window_scale_factor\": 2.0000",
            "\"date_trigger\"",
            "\"trip-date_day_3\"",
            "\"status\": \"pass\"",
            "\"date_cells\": [",
        ] {
            assert!(json.contains(needle), "json should contain {needle}");
        }
        // `date_cells` is a top-level field alongside `entities`, not nested inside it.
        let entities_pos = json.find("\"entities\"").expect("entities field");
        let cells_pos = json.find("\"date_cells\"").expect("top-level date_cells");
        assert!(
            cells_pos > entities_pos,
            "date_cells should follow entities"
        );
        assert!(json.trim_start().starts_with('{'));
        assert!(json.trim_end().ends_with('}'));
    }

    #[test]
    fn missing_entities_render_as_null_bounds() {
        let record = record_for("date_panel", None, "missing", None, None);
        assert!(!record.found);
        assert!(record.logical.is_none());
        let manifest = RichManifest {
            scenario: "initial".to_string(),
            viewport_logical: [1280, 860],
            viewport_physical: [1280, 860],
            window_scale_factor: None,
            ui_scale: None,
            image_size: [0, 0],
            screenshot_file: "initial.png".to_string(),
            status: "fail".to_string(),
            message: "missing".to_string(),
            entities: vec![record],
            date_cells: vec![],
        };
        let json = manifest.to_json();
        assert!(json.contains("\"found\": false"));
        assert!(json.contains("\"bounds_logical\": null"));
    }
}

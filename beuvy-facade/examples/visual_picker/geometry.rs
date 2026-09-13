//! Pure geometry checks for visual scenarios (display-independent).
//!
//! Operates on [`crate::manifest`] records with no window access so every
//! assertion is headless-testable. Native runs feed real layout bounds;
//! headless tests feed synthetic records. Never guesses coordinates.

use crate::manifest::{DateCellRecord, EntityRecord, LogicalBounds};

/// Tolerance for containment (rounding/layout jitter).
pub const CONTAIN_EPS: f32 = 1.0;

/// Bounds are finite with positive area.
pub fn bounds_valid(bounds: &LogicalBounds) -> bool {
    bounds.width > 0.0
        && bounds.height > 0.0
        && bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.width.is_finite()
        && bounds.height.is_finite()
}

/// Finds a record by stable key.
pub fn find<'a>(entities: &'a [EntityRecord], key: &str) -> Option<&'a EntityRecord> {
    entities.iter().find(|record| record.key == key)
}

/// Viewport must be non-zero; scales must be positive when present.
pub fn viewport_valid(
    logical: [u32; 2],
    physical: [u32; 2],
    window_scale: Option<f32>,
    ui_scale: Option<f32>,
) -> Result<(), String> {
    if logical[0] == 0 || logical[1] == 0 {
        return Err(format!("logical viewport {logical:?} must be non-zero"));
    }
    if physical[0] == 0 || physical[1] == 0 {
        return Err(format!("physical viewport {physical:?} must be non-zero"));
    }
    if physical[0] < logical[0] || physical[1] < logical[1] {
        return Err(format!(
            "physical {physical:?} smaller than logical {logical:?}"
        ));
    }
    for (label, scale) in [("window", window_scale), ("ui", ui_scale)] {
        if let Some(scale) = scale
            && !(scale.is_finite() && scale > 0.0)
        {
            return Err(format!("{label} scale {scale} must be finite positive"));
        }
    }
    Ok(())
}

/// Requires each key to exist with valid logical bounds.
pub fn require_bounds(entities: &[EntityRecord], keys: &[&str]) -> Result<(), String> {
    for key in keys {
        let Some(record) = find(entities, key) else {
            return Err(format!("missing entity '{key}'"));
        };
        if !record.found {
            return Err(format!("entity '{key}' not found ({})", record.detail));
        }
        let Some(bounds) = record.logical else {
            return Err(format!("entity '{key}' has no layout bounds yet"));
        };
        if !bounds_valid(&bounds) {
            return Err(format!(
                "entity '{key}' has invalid bounds {}x{} at {},{}",
                bounds.width, bounds.height, bounds.x, bounds.y
            ));
        }
    }
    Ok(())
}

/// True when bounds sit inside the logical viewport origin.
pub fn inside_viewport(bounds: &LogicalBounds, viewport: [u32; 2]) -> bool {
    bounds.x + CONTAIN_EPS >= 0.0
        && bounds.y + CONTAIN_EPS >= 0.0
        && bounds.x + bounds.width <= viewport[0] as f32 + CONTAIN_EPS
        && bounds.y + bounds.height <= viewport[1] as f32 + CONTAIN_EPS
}

/// Open panel must exist, have bounds, and stay inside the viewport.
pub fn panel_inside_viewport(
    entities: &[EntityRecord],
    panel_key: &str,
    viewport: [u32; 2],
) -> Result<(), String> {
    let Some(panel) = find(entities, panel_key) else {
        return Err(format!("missing panel '{panel_key}'"));
    };
    if !panel.found {
        return Err(format!("panel '{panel_key}' not found"));
    }
    let Some(bounds) = panel.logical else {
        return Err(format!("panel '{panel_key}' has no bounds yet"));
    };
    if !bounds_valid(&bounds) {
        return Err(format!("panel '{panel_key}' has invalid bounds"));
    }
    if !inside_viewport(&bounds, viewport) {
        return Err(format!(
            "panel '{panel_key}' escapes viewport {viewport:?}: \
             at {},{} size {}x{}",
            bounds.x, bounds.y, bounds.width, bounds.height
        ));
    }
    Ok(())
}

/// True when child starts inside a vertical-scroll panel (bottom may overflow).
pub fn rect_inside_scroll(inner: &LogicalBounds, outer: &LogicalBounds) -> bool {
    inner.x + CONTAIN_EPS >= outer.x
        && inner.x + inner.width <= outer.x + outer.width + CONTAIN_EPS
        && inner.y + CONTAIN_EPS >= outer.y
        && inner.y <= outer.y + outer.height + CONTAIN_EPS
}

/// Every child must start inside its scrollable panel (bottom may overflow).
pub fn children_inside_panel(
    entities: &[EntityRecord],
    panel_key: &str,
    child_keys: &[&str],
) -> Result<(), String> {
    let Some(panel) = find(entities, panel_key) else {
        return Err(format!("missing panel '{panel_key}'"));
    };
    let Some(panel_bounds) = panel.logical else {
        return Err(format!("panel '{panel_key}' has no bounds yet"));
    };
    for key in child_keys {
        let Some(child) = find(entities, key) else {
            continue;
        };
        if !child.found {
            continue;
        }
        let Some(bounds) = child.logical else {
            continue;
        };
        if !rect_inside_scroll(&bounds, &panel_bounds) {
            return Err(format!(
                "child '{key}' escapes panel '{panel_key}': \
                 child {},{} {}x{} panel {},{} {}x{}",
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
                panel_bounds.x,
                panel_bounds.y,
                panel_bounds.width,
                panel_bounds.height
            ));
        }
    }
    Ok(())
}

/// Date grid must hold 42 found cells with stable names.
pub fn check_date_grid(cells: &[DateCellRecord], expected_prefix: &str) -> Result<(), String> {
    if cells.len() != 42 {
        return Err(format!(
            "date grid has {} cells, want 42 in seven columns",
            cells.len()
        ));
    }
    for (index, cell) in cells.iter().enumerate() {
        if cell.cell != index as u8 {
            return Err(format!(
                "date cell {index} out of order (got {})",
                cell.cell
            ));
        }
        let want = format!("{expected_prefix}_day_{index}");
        if cell.name != want {
            return Err(format!(
                "date cell {index} name '{}' differs from '{want}'",
                cell.name
            ));
        }
        if !cell.found {
            return Err(format!("date cell {index} '{want}' not found"));
        }
        if let Some(bounds) = cell.logical {
            // Hidden `Display::None` subtrees keep zero-area layout; treat as
            // not-yet-laid-out like `None` instead of a layout defect.
            if bounds.width == 0.0 && bounds.height == 0.0 {
                continue;
            }
            if !bounds_valid(&bounds) {
                return Err(format!("date cell {index} has invalid bounds"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{DateCellRecord, EntityRecord, LogicalBounds};

    fn record(key: &str, x: f32, y: f32, w: f32, h: f32) -> EntityRecord {
        EntityRecord {
            key: key.to_string(),
            found: true,
            entity: Some(1),
            detail: String::new(),
            logical: Some(LogicalBounds {
                x,
                y,
                width: w,
                height: h,
            }),
            physical: Some([w * 2.0, h * 2.0]),
        }
    }

    fn missing(key: &str) -> EntityRecord {
        EntityRecord {
            key: key.to_string(),
            found: false,
            entity: None,
            detail: "missing".to_string(),
            logical: None,
            physical: None,
        }
    }

    fn cells(prefix: &str) -> Vec<DateCellRecord> {
        (0..42u8)
            .map(|cell| DateCellRecord {
                cell,
                name: format!("{prefix}_day_{cell}"),
                found: true,
                logical: None,
            })
            .collect()
    }

    #[test]
    fn viewport_rejects_zero_and_bad_scales() {
        assert!(viewport_valid([1280, 860], [2560, 1720], Some(2.0), Some(1.0)).is_ok());
        assert!(viewport_valid([0, 860], [1280, 860], None, None).is_err());
        assert!(viewport_valid([1280, 860], [0, 860], None, None).is_err());
        assert!(viewport_valid([1280, 860], [640, 430], None, None).is_err());
        assert!(viewport_valid([1280, 860], [2560, 1720], Some(0.0), None).is_err());
    }

    #[test]
    fn require_bounds_reports_missing_and_invalid() {
        let entities = vec![record("date_trigger", 8.0, 8.0, 160.0, 32.0)];
        assert!(require_bounds(&entities, &["date_trigger"]).is_ok());
        assert!(require_bounds(&entities, &["date_panel"]).is_err());
        let bad = vec![missing("date_panel")];
        assert!(require_bounds(&bad, &["date_panel"]).is_err());
        let zero = vec![record("root", 0.0, 0.0, 0.0, 0.0)];
        assert!(require_bounds(&zero, &["root"]).is_err());
    }

    #[test]
    fn panel_and_children_containment() {
        let entities = vec![
            record("date_panel", 8.0, 40.0, 300.0, 280.0),
            record("date_grid", 12.0, 80.0, 292.0, 200.0),
        ];
        assert!(panel_inside_viewport(&entities, "date_panel", [1280, 860]).is_ok());
        assert!(children_inside_panel(&entities, "date_panel", &["date_grid"]).is_ok());
        let escaped = vec![
            record("date_panel", 8.0, 40.0, 300.0, 280.0),
            record("date_grid", 400.0, 80.0, 292.0, 200.0),
        ];
        assert!(children_inside_panel(&escaped, "date_panel", &["date_grid"]).is_err());
        let outside = vec![record("date_panel", 1200.0, 800.0, 300.0, 280.0)];
        assert!(panel_inside_viewport(&outside, "date_panel", [1280, 860]).is_err());
    }

    #[test]
    fn date_grid_needs_42_ordered_cells() {
        assert!(check_date_grid(&cells("trip-date"), "trip-date").is_ok());
        let short = cells("trip-date")[..10].to_vec();
        assert!(check_date_grid(&short, "trip-date").is_err());
        let mut renamed = cells("trip-date");
        renamed[3].name = "wrong".to_string();
        assert!(check_date_grid(&renamed, "trip-date").is_err());
    }

    #[test]
    fn scroll_panel_allows_bottom_overflow_but_not_side_escape() {
        let panel = crate::manifest::LogicalBounds {
            x: 302.0,
            y: 477.0,
            width: 666.0,
            height: 300.0,
        };
        let grid = crate::manifest::LogicalBounds {
            x: 302.0,
            y: 519.0,
            width: 656.0,
            height: 272.0,
        };
        assert!(
            rect_inside_scroll(&grid, &panel),
            "scrollable 14px bottom overflow must pass"
        );
        let side = crate::manifest::LogicalBounds {
            x: 604.0,
            y: 519.0,
            width: 656.0,
            height: 272.0,
        };
        assert!(
            !rect_inside_scroll(&side, &panel),
            "horizontal escape must fail"
        );
        let above = crate::manifest::LogicalBounds {
            x: 302.0,
            y: 400.0,
            width: 100.0,
            height: 20.0,
        };
        assert!(!rect_inside_scroll(&above, &panel), "above-top must fail");
        let far = crate::manifest::LogicalBounds {
            x: 302.0,
            y: 900.0,
            width: 90.0,
            height: 42.0,
        };
        assert!(
            !rect_inside_scroll(&far, &panel),
            "starting past bottom must fail"
        );
    }

    #[test]
    fn date_grid_treats_hidden_zero_area_as_not_laid_out() {
        let mut hidden = cells("trip-date");
        for cell in &mut hidden {
            cell.logical = Some(crate::manifest::LogicalBounds {
                x: 302.0,
                y: 429.0,
                width: 0.0,
                height: 0.0,
            });
        }
        assert!(
            check_date_grid(&hidden, "trip-date").is_ok(),
            "closed Display::None cells must pass"
        );
        let mut bad = cells("trip-date");
        bad[5].logical = Some(crate::manifest::LogicalBounds {
            x: 0.0,
            y: 0.0,
            width: -4.0,
            height: 10.0,
        });
        assert!(check_date_grid(&bad, "trip-date").is_err());
    }
}

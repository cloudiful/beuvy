//! Scenario matrix expectations (display-independent).
//!
//! Pure checks over [`crate::manifest`] records plus tiny ECS snapshots.
//! Driving stays in [`crate::driver`]; layout math in [`crate::geometry`].

use crate::driver::DATE_PICKER_NAME;
use crate::geometry;
use crate::manifest::{DateCellRecord, EntityRecord};

/// Minimal ECS snapshot the runner extracts without layout.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScenarioState {
    /// Trip date picker open flag.
    pub date_open: bool,
    /// Trip time picker open flag.
    pub time_open: bool,
    /// Disabled return-date picker open flag.
    pub disabled_open: bool,
    /// Disabled trigger carries `DisabledButton`.
    pub disabled_trigger: bool,
    /// Date value changed after driving (select/step).
    pub date_changed: bool,
    /// Time value changed after driving (step).
    pub time_changed: bool,
    /// A scroll container was offset before opening.
    pub scrolled: bool,
}

/// Expected `(date_open, time_open)` for each visual scenario.
pub fn expected_open(scenario: &str) -> Option<(bool, bool)> {
    match scenario {
        "initial" | "disabled" => Some((false, false)),
        "date-open" | "date-select" | "scroll-then-open" => Some((true, false)),
        "time-open" => Some((false, true)),
        _ => None,
    }
}

/// Visible roots/triggers that must always have valid bounds.
const ALWAYS_KEYS: &[&str] = &[
    "root",
    "date_root",
    "date_trigger",
    "time_root",
    "time_trigger",
];

/// Verifies viewport, visible bounds, open-panel placement, and grid shape.
pub fn verify_manifest(
    scenario: &str,
    entities: &[EntityRecord],
    cells: &[DateCellRecord],
    viewport_logical: [u32; 2],
    viewport_physical: [u32; 2],
    window_scale: Option<f32>,
    ui_scale: Option<f32>,
    state: &ScenarioState,
) -> Result<(), String> {
    let Some((want_date, want_time)) = expected_open(scenario) else {
        return Err(format!("unknown scenario '{scenario}'"));
    };
    if state.date_open != want_date {
        return Err(format!(
            "scenario '{scenario}' date open={} want {want_date}",
            state.date_open
        ));
    }
    if state.time_open != want_time {
        return Err(format!(
            "scenario '{scenario}' time open={} want {want_time}",
            state.time_open
        ));
    }
    geometry::viewport_valid(
        viewport_logical,
        viewport_physical,
        window_scale,
        ui_scale,
    )
    .map_err(|e| format!("scenario '{scenario}': {e}"))?;
    geometry::require_bounds(entities, ALWAYS_KEYS)
        .map_err(|e| format!("scenario '{scenario}': {e}"))?;
    // Open panels stay inside the viewport; closed panels only need presence.
    if want_date {
        geometry::panel_inside_viewport(entities, "date_panel", viewport_logical)
            .map_err(|e| format!("scenario '{scenario}': {e}"))?;
        geometry::children_inside_panel(entities, "date_panel", &["date_grid"])
            .map_err(|e| format!("scenario '{scenario}': {e}"))?;
    } else {
        require_found(entities, &["date_panel", "time_panel"], scenario)?;
    }
    if want_time {
        geometry::panel_inside_viewport(entities, "time_panel", viewport_logical)
            .map_err(|e| format!("scenario '{scenario}': {e}"))?;
    }
    // Grid shape always holds (42 cells, seven columns via count/order).
    geometry::check_date_grid(cells, DATE_PICKER_NAME)
        .map_err(|e| format!("scenario '{scenario}': {e}"))?;
    // When open, day cells with layout must stay inside the panel.
    if want_date {
        check_cells_inside_panel(entities, cells, scenario)?;
    }
    Ok(())
}

/// Verifies value/disabled/scroll transitions available without layout.
pub fn verify_state(scenario: &str, state: &ScenarioState) -> Result<(), String> {
    match scenario {
        "initial" => {
            if state.date_changed || state.time_changed {
                return Err("initial must not change values".to_string());
            }
            Ok(())
        }
        "date-open" => Ok(()),
        "date-select" => {
            if !state.date_changed {
                return Err(
                    "date-select must change the trip-date value via a day cell".to_string(),
                );
            }
            Ok(())
        }
        "time-open" => {
            if !state.time_changed {
                return Err(
                    "time-open must step the trip-time value via the stepper".to_string(),
                );
            }
            Ok(())
        }
        "disabled" => {
            if state.disabled_open {
                return Err("disabled return-date must remain closed".to_string());
            }
            if !state.disabled_trigger {
                return Err("disabled trigger must carry DisabledButton".to_string());
            }
            if state.date_open || state.time_open {
                return Err("disabled must not open trip pickers".to_string());
            }
            Ok(())
        }
        "scroll-then-open" => {
            if !state.scrolled {
                return Err("scroll-then-open must offset a scroll container".to_string());
            }
            Ok(())
        }
        _ => Err(format!("unknown scenario '{scenario}'")),
    }
}

/// Full run check: manifest geometry plus state transitions.
pub fn verify_run(
    scenario: &str,
    entities: &[EntityRecord],
    cells: &[DateCellRecord],
    viewport_logical: [u32; 2],
    viewport_physical: [u32; 2],
    window_scale: Option<f32>,
    ui_scale: Option<f32>,
    state: &ScenarioState,
) -> Result<(), String> {
    verify_state(scenario, state)?;
    verify_manifest(
        scenario,
        entities,
        cells,
        viewport_logical,
        viewport_physical,
        window_scale,
        ui_scale,
        state,
    )?;
    Ok(())
}

fn require_found(entities: &[EntityRecord], keys: &[&str], scenario: &str) -> Result<(), String> {
    for key in keys {
        let Some(record) = geometry::find(entities, key) else {
            return Err(format!("scenario '{scenario}': missing entity '{key}'"));
        };
        if !record.found {
            return Err(format!(
                "scenario '{scenario}': entity '{key}' not found ({})",
                record.detail
            ));
        }
    }
    Ok(())
}

fn check_cells_inside_panel(
    entities: &[EntityRecord],
    cells: &[DateCellRecord],
    scenario: &str,
) -> Result<(), String> {
    let Some(panel) = geometry::find(entities, "date_panel") else {
        return Err(format!("scenario '{scenario}': missing panel 'date_panel'"));
    };
    let Some(panel_bounds) = panel.logical else {
        return Err(format!("scenario '{scenario}': panel 'date_panel' has no bounds"));
    };
    for cell in cells {
        let Some(bounds) = cell.logical else { continue };
        if bounds.width == 0.0 && bounds.height == 0.0 {
            continue;
        }
        if !geometry::bounds_valid(&bounds) {
            return Err(format!(
                "scenario '{scenario}': cell {} has invalid bounds",
                cell.cell
            ));
        }
        if !geometry::rect_inside_scroll(&bounds, &panel_bounds) {
            return Err(format!(
                "scenario '{scenario}': cell {} escapes date_panel",
                cell.cell
            ));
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
            physical: Some([w, h]),
        }
    }

    fn panel(key: &str, inside: bool) -> EntityRecord {
        if inside {
            record(key, 8.0, 40.0, 300.0, 200.0)
        } else {
            EntityRecord {
                key: key.to_string(),
                found: true,
                entity: Some(1),
                detail: "open=false".to_string(),
                logical: None,
                physical: None,
            }
        }
    }

    fn base_entities(date_open: bool, time_open: bool) -> Vec<EntityRecord> {
        vec![
            record("root", 0.0, 0.0, 1280.0, 860.0),
            record("date_root", 8.0, 8.0, 300.0, 40.0),
            record("date_trigger", 8.0, 8.0, 160.0, 32.0),
            panel("date_panel", date_open),
            record("time_root", 8.0, 56.0, 300.0, 40.0),
            record("time_trigger", 8.0, 56.0, 160.0, 32.0),
            panel("time_panel", time_open),
            record("date_grid", 12.0, 80.0, 292.0, 150.0),
        ]
    }

    fn cells() -> Vec<DateCellRecord> {
        (0..42u8)
            .map(|cell| DateCellRecord {
                cell,
                name: format!("trip-date_day_{cell}"),
                found: true,
                logical: None,
            })
            .collect()
    }

    fn state_for(scenario: &str) -> ScenarioState {
        let (date_open, time_open) = expected_open(scenario).unwrap_or((false, false));
        ScenarioState {
            date_open,
            time_open,
            disabled_open: false,
            disabled_trigger: scenario == "disabled",
            date_changed: scenario == "date-select",
            time_changed: scenario == "time-open",
            scrolled: scenario == "scroll-then-open",
        }
    }

    #[test]
    fn every_scenario_has_expected_open() {
        for name in [
            "initial",
            "date-open",
            "date-select",
            "time-open",
            "disabled",
            "scroll-then-open",
        ] {
            assert!(expected_open(name).is_some(), "{name} must be known");
        }
        assert!(expected_open("bogus").is_none());
        assert_eq!(expected_open("initial"), Some((false, false)));
        assert_eq!(expected_open("date-select"), Some((true, false)));
        assert_eq!(expected_open("time-open"), Some((false, true)));
    }

    #[test]
    fn manifest_passes_for_each_scenario_shape() {
        for name in [
            "initial",
            "date-open",
            "date-select",
            "time-open",
            "disabled",
            "scroll-then-open",
        ] {
            let (date_open, time_open) = expected_open(name).expect("known");
            let state = state_for(name);
            let result = verify_manifest(
                name,
                &base_entities(date_open, time_open),
                &cells(),
                [1280, 860],
                [2560, 1720],
                Some(2.0),
                Some(1.0),
                &state,
            );
            assert!(result.is_ok(), "{name} should pass: {result:?}");
        }
    }

    #[test]
    fn manifest_rejects_open_mismatch_and_escapes() {
        let state = ScenarioState {
            date_open: false,
            ..Default::default()
        };
        let err = verify_manifest(
            "date-open",
            &base_entities(false, false),
            &cells(),
            [1280, 860],
            [1280, 860],
            None,
            None,
            &state,
        )
        .expect_err("must reject closed date-open");
        assert!(err.contains("date-open") && err.contains("open"));
        let mut bad_cells = cells();
        bad_cells.pop();
        let state = state_for("initial");
        let err = verify_manifest(
            "initial",
            &base_entities(false, false),
            &bad_cells,
            [1280, 860],
            [1280, 860],
            None,
            None,
            &state,
        )
        .expect_err("must reject short grid");
        assert!(err.contains("42"));
    }

    #[test]
    fn state_checks_cover_transitions() {
        assert!(verify_state("initial", &state_for("initial")).is_ok());
        assert!(verify_state("date-select", &state_for("date-select")).is_ok());
        assert!(verify_state("time-open", &state_for("time-open")).is_ok());
        assert!(verify_state("disabled", &state_for("disabled")).is_ok());
        assert!(verify_state("scroll-then-open", &state_for("scroll-then-open")).is_ok());
        let mut missing = state_for("date-select");
        missing.date_changed = false;
        assert!(verify_state("date-select", &missing).is_err());
        let mut stepped = state_for("time-open");
        stepped.time_changed = false;
        assert!(verify_state("time-open", &stepped).is_err());
        let mut opened = state_for("disabled");
        opened.disabled_open = true;
        assert!(verify_state("disabled", &opened).is_err());
        let mut flat = state_for("scroll-then-open");
        flat.scrolled = false;
        assert!(verify_state("scroll-then-open", &flat).is_err());
    }
}

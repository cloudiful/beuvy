//! Named picker bounds collection for the visual smoke runner.
//!
//! Locates trip date/time roots, triggers, panels, grid, and day cells by
//! stable form names and picker markers, then records layout bounds from
//! [`ComputedNode`] + [`UiGlobalTransform`]. No screen coordinates.

use crate::driver;
use crate::manifest;
use beuvy_components::picker::{DatePickerDayButton, DatePickerGrid};
use beuvy_components::{DatePicker, TimePicker};
use beuvy_runtime::button::Button;
use bevy::prelude::*;

/// Collects named bounds for root, picker roots/triggers/panels, grid, cells.
#[allow(clippy::too_many_arguments)]
pub fn collect_picker_records(
    date_pickers: &Query<(Entity, &DatePicker)>,
    time_pickers: &Query<(Entity, &TimePicker)>,
    buttons: &Query<&Button>,
    date_grids: &Query<(Entity, &DatePickerGrid)>,
    date_days: &Query<(Entity, &DatePickerDayButton)>,
    layouts: &Query<(&ComputedNode, &UiGlobalTransform)>,
    roots: &Query<(Entity, &ComputedNode, &UiGlobalTransform), (With<Node>, Without<ChildOf>)>,
) -> (Vec<manifest::EntityRecord>, Vec<manifest::DateCellRecord>) {
    let mut entities = Vec::with_capacity(8);
    match roots.iter().max_by(|(_, a, _), (_, b, _)| {
        (a.size().x * a.size().y)
            .partial_cmp(&(b.size().x * b.size().y))
            .unwrap_or(std::cmp::Ordering::Equal)
    }) {
        Some((entity, c, t)) => entities.push(manifest::record_for(
            "root",
            Some(entity),
            "fullscreen app root",
            Some(c),
            Some(t),
        )),
        None => entities.push(manifest::record_for(
            "root",
            None,
            "app root not materialized",
            None,
            None,
        )),
    }
    let date_root = date_pickers
        .iter()
        .find(|(_, p)| p.name == driver::DATE_PICKER_NAME)
        .map(|(e, _)| e);
    let time_root = time_pickers
        .iter()
        .find(|(_, p)| p.name == driver::TIME_PICKER_NAME)
        .map(|(e, _)| e);
    if let Some(root) = date_root
        && let Ok((_, picker)) = date_pickers.get(root)
    {
        entities.push(snap(
            "date_root",
            root,
            &format!("{} open={}", picker.name, picker.open),
            layouts,
        ));
        let name = buttons
            .get(picker.trigger)
            .map(|b| b.name.clone())
            .unwrap_or_default();
        entities.push(snap(
            "date_trigger",
            picker.trigger,
            &format!("{name} open={}", picker.open),
            layouts,
        ));
        entities.push(snap(
            "date_panel",
            picker.panel,
            &format!("open={}", picker.open),
            layouts,
        ));
    } else {
        entities.push(manifest::record_for(
            "date_root",
            None,
            format!("missing {}", driver::DATE_PICKER_NAME),
            None,
            None,
        ));
    }
    if let Some(root) = time_root
        && let Ok((_, picker)) = time_pickers.get(root)
    {
        entities.push(snap(
            "time_root",
            root,
            &format!("{} open={}", picker.name, picker.open),
            layouts,
        ));
        let name = buttons
            .get(picker.trigger)
            .map(|b| b.name.clone())
            .unwrap_or_default();
        entities.push(snap(
            "time_trigger",
            picker.trigger,
            &format!("{name} open={}", picker.open),
            layouts,
        ));
        entities.push(snap(
            "time_panel",
            picker.panel,
            &format!("open={}", picker.open),
            layouts,
        ));
    } else {
        entities.push(manifest::record_for(
            "time_root",
            None,
            format!("missing {}", driver::TIME_PICKER_NAME),
            None,
            None,
        ));
    }
    match date_root.and_then(|root| {
        date_grids
            .iter()
            .find(|(_, m)| m.picker == root)
            .map(|(e, _)| e)
    }) {
        Some(grid) => entities.push(snap("date_grid", grid, "trip-date grid", layouts)),
        None => entities.push(manifest::record_for(
            "date_grid",
            None,
            "trip-date grid not materialized",
            None,
            None,
        )),
    }
    let mut date_cells = Vec::new();
    if let Some(root) = date_root {
        let mut cells: Vec<(u8, Entity)> = date_days
            .iter()
            .filter(|(_, m)| m.picker == root)
            .map(|(e, m)| (m.cell, e))
            .collect();
        cells.sort_by_key(|(cell, _)| *cell);
        for (cell, entity) in cells.into_iter().take(42) {
            let name = buttons
                .get(entity)
                .map(|b| b.name.clone())
                .unwrap_or_else(|_| format!("{}_day_{cell}", driver::DATE_PICKER_NAME));
            let (computed, transform) = layouts
                .get(entity)
                .ok()
                .map(|(c, t)| (Some(c), Some(t)))
                .unwrap_or((None, None));
            date_cells.push(manifest::DateCellRecord {
                cell,
                name,
                found: true,
                logical: computed
                    .zip(transform)
                    .map(|(c, t)| manifest::logical_bounds(c, t)),
            });
        }
    }
    (entities, date_cells)
}

fn snap(
    key: &str,
    entity: Entity,
    detail: &str,
    layouts: &Query<(&ComputedNode, &UiGlobalTransform)>,
) -> manifest::EntityRecord {
    let (computed, transform) = layouts
        .get(entity)
        .ok()
        .map(|(c, t)| (Some(c), Some(t)))
        .unwrap_or((None, None));
    manifest::record_for(key, Some(entity), detail, computed, transform)
}

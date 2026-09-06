//! Empty date-cell visuals: transparent override plus sync enforcement.
//!
//! Out-of-month (`None`) cells keep their fixed Monday-first 6x7/42-cell grid
//! slot, stable `*_day_{cell}` name, and [`DatePickerDayButton`] marker, but
//! render nothing and accept no interaction. Every visual state resolves to
//! fully transparent background/border/outline, with [`Pickable::IGNORE`] plus
//! [`DisabledButton`] blocking interaction. Real days restore the normal
//! `button-root` palette when month navigation makes them visible again.

use super::date_picker::{DatePicker, DatePickerDayButton, date_for_cell};
use super::shared::sync_day_cell_node_layout;
use beuvy_runtime::interaction_style::UiStateVisualStyles;
use beuvy_runtime::style::{resolve_classes_with_fallback, root_visual_styles_from_patch};
use beuvy_runtime::utility::{UtilityVal, UtilityVisualStylePatch};
use bevy::prelude::*;

/// Transparent color reference for out-of-month cells (`#00000000`, alpha 0).
const EMPTY_CELL_TRANSPARENT: &str = "#00000000";

/// Visually absent override for out-of-month (`None`) day cells.
///
/// Every state (base/hover/active/focus/disabled) resolves to a fully
/// transparent background/border/outline so later date-state runs cannot
/// reapply the normal disabled button palette to these grid slots. Text is
/// already empty; picking is blocked via [`Pickable::IGNORE`] plus
/// [`DisabledButton`](beuvy_runtime::button::DisabledButton).
pub(crate) fn empty_day_visual_styles() -> UiStateVisualStyles {
    fn transparent_patch() -> UtilityVisualStylePatch {
        UtilityVisualStylePatch {
            background_color: Some(EMPTY_CELL_TRANSPARENT.to_string()),
            border_color: Some(EMPTY_CELL_TRANSPARENT.to_string()),
            outline_width: Some(UtilityVal::Px(0.0)),
            outline_color: Some(EMPTY_CELL_TRANSPARENT.to_string()),
            ..Default::default()
        }
    }
    UiStateVisualStyles {
        base: transparent_patch(),
        hover: transparent_patch(),
        active: transparent_patch(),
        focus: transparent_patch(),
        disabled: transparent_patch(),
    }
}

/// Normal day-button visuals (`button-root` with no extra class).
///
/// Day cells are built with a default [`AddButton`](beuvy_runtime::button::AddButton)
/// (no `class`), so restoring means re-resolving `button-root`. Used when a
/// cell transitions from empty to a real day during month navigation.
pub(crate) fn default_day_visual_styles() -> Option<UiStateVisualStyles> {
    let patch = resolve_classes_with_fallback("button-root", None, "button root");
    root_visual_styles_from_patch(&patch)
}

/// Enforces empty-cell visuals after button materialization.
///
/// Button materialization (`ButtonSet::Build`) inserts the normal
/// `button-root` palette for every day cell, including out-of-month slots.
/// Running this in [`PostUpdate`] (after all `Update` commands flush)
/// guarantees the transparent override wins for empty slots while real days
/// regain the normal frame.
///
/// Runs every frame (not just on [`Changed`]\(<DatePicker>\)) so any later
/// materialization that re-inserts the normal palette is immediately
/// corrected before render; the 42-cell grid shape is untouched.
pub fn sync_empty_day_cell_styles(
    mut commands: Commands,
    pickers: Query<(Entity, &DatePicker)>,
    days: Query<(Entity, &DatePickerDayButton)>,
    styles: Query<&UiStateVisualStyles>,
    mut day_nodes: Query<&mut Node>,
) {
    for (root, picker) in &pickers {
        for (entity, marker) in &days {
            if marker.picker != root {
                continue;
            }
            let empty = date_for_cell(picker.visible_month, marker.cell).is_none();
            let Ok(mut ec) = commands.get_entity(entity) else {
                continue;
            };
            if let Ok(mut node) = day_nodes.get_mut(entity) {
                sync_day_cell_node_layout(&mut node, empty);
            }
            if empty {
                let already_transparent = styles.get(entity).is_ok_and(|current| {
                    current.base.background_color.as_deref() == Some(EMPTY_CELL_TRANSPARENT)
                });
                if !already_transparent {
                    ec.try_insert(empty_day_visual_styles());
                }
                // Always reassert NONE colors for empty slots; setting the
                // same NONE value is idempotent and cannot reintroduce the
                // disabled frame, while covering the first frame before the
                // resolver converges.
                ec.try_insert(BackgroundColor(Color::NONE));
                ec.try_insert(BorderColor::all(Color::NONE));
            } else {
                // Real day: only restore when stale transparent from a prior
                // empty month remains; otherwise leave the normal palette
                // (and its themed background from the resolver) untouched to
                // avoid per-frame churn.
                let needs_restore = match styles.get(entity) {
                    Ok(current) => {
                        current.base.background_color.as_deref() == Some(EMPTY_CELL_TRANSPARENT)
                    }
                    Err(_) => true,
                };
                if needs_restore {
                    if let Some(normal) = default_day_visual_styles() {
                        ec.try_insert(normal);
                    } else {
                        ec.try_remove::<UiStateVisualStyles>();
                    }
                }
            }
        }
    }
}

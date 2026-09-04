//! Shared picker helpers: fallback, panel nodes, ownership.
//!
//! All value fallback goes through [`DateRange`]/[`TimeRange`] clamping.
//! Panel nodes use [`scroll_container_node`] plus stable [`Node`] defaults;
//! placement itself stays with [`PopupPanel`].

use beuvy_runtime::button::ButtonLabel;
use beuvy_runtime::scroll_container_node;
use beuvy_runtime::text::AddText;
use beuvy_runtime::utility::{UtilityRect, UtilityStylePatch, UtilityVal};
use bevy::prelude::*;

use crate::{DateRange, DateValue, TimeRange, TimeValue};

/// Stable panel elevation shared by date and time popups.
pub const PICKER_PANEL_Z: i32 = 20;
/// Calendar-sized panel cap: fits a 6x7 grid plus header, still scrolls.
pub const DATE_PANEL_MAX_HEIGHT: f32 = 300.0;
/// Compact cap for the time stepper panel.
pub const TIME_PANEL_MAX_HEIGHT: f32 = 180.0;
/// Stable date fallback when the builder value is invalid and no `min` exists.
pub const FALLBACK_DATE_ISO: &str = "2000-01-01";
/// Stable time fallback when the builder value is invalid and no `min` exists.
pub const FALLBACK_TIME_ISO: &str = "00:00";

/// Resolves a date builder string into a typed value.
///
/// Valid input is clamped to `range`; invalid input falls back to
/// `range.min()` when present, otherwise [`FALLBACK_DATE_ISO`], then clamped.
#[must_use]
pub fn resolve_date_initial(value: &str, range: DateRange) -> DateValue {
    match DateValue::from_iso(value) {
        Ok(parsed) => range.clamp(parsed),
        Err(_) => {
            let fallback = range.min().unwrap_or_else(|| {
                DateValue::from_iso(FALLBACK_DATE_ISO).expect("fallback date is valid")
            });
            range.clamp(fallback)
        }
    }
}

/// Resolves a time builder string into a typed value.
///
/// Valid input is clamped to `range`; invalid input falls back to
/// `range.min()` when present, otherwise [`FALLBACK_TIME_ISO`], then clamped.
#[must_use]
pub fn resolve_time_initial(value: &str, range: TimeRange) -> TimeValue {
    match TimeValue::from_iso(value) {
        Ok(parsed) => range.clamp(parsed),
        Err(_) => {
            let fallback = range.min().unwrap_or_else(|| {
                TimeValue::from_iso(FALLBACK_TIME_ISO).expect("fallback time is valid")
            });
            range.clamp(fallback)
        }
    }
}

fn parse_panel_patch(classes: Option<&str>, context: &str) -> Option<UtilityStylePatch> {
    let raw = classes?.trim();
    if raw.is_empty() {
        return None;
    }
    match beuvy_runtime::parse_utility_classes(raw) {
        Ok(patch) => Some(patch),
        Err(error) => {
            bevy::log::warn!(
                "failed to resolve {context} classes `{raw}`: {}; using stable defaults",
                error.reason
            );
            None
        }
    }
}

fn utility_val_to_val(value: UtilityVal) -> Val {
    match value {
        UtilityVal::Auto => Val::Auto,
        UtilityVal::Px(value) => Val::Px(value),
        UtilityVal::Percent(value) => Val::Percent(value),
        UtilityVal::Vw(value) => Val::Vw(value),
        UtilityVal::Vh(value) => Val::Vh(value),
    }
}

fn utility_rect_to_uirect(value: &UtilityRect) -> UiRect {
    UiRect {
        left: value.left.map(utility_val_to_val).unwrap_or(Val::ZERO),
        right: value.right.map(utility_val_to_val).unwrap_or(Val::ZERO),
        top: value.top.map(utility_val_to_val).unwrap_or(Val::ZERO),
        bottom: value.bottom.map(utility_val_to_val).unwrap_or(Val::ZERO),
    }
}

/// Applies the safe layout subset from a utility patch.
///
/// Owner invariants (`display`, `position_type`, `overflow`, `max_height`
/// for popups, `flex_direction` for picker roots) are re-asserted by the
/// caller after this runs, so classes cannot break open/close ownership.
fn apply_layout_subset(node: &mut Node, patch: &UtilityStylePatch) {
    if let Some(value) = patch.width {
        node.width = utility_val_to_val(value);
    }
    if let Some(value) = patch.min_width {
        node.min_width = utility_val_to_val(value);
    }
    if let Some(value) = patch.max_width {
        node.max_width = utility_val_to_val(value);
    }
    if let Some(value) = patch.height {
        node.height = utility_val_to_val(value);
    }
    if let Some(value) = patch.min_height {
        node.min_height = utility_val_to_val(value);
    }
    if let Some(value) = patch.row_gap {
        node.row_gap = utility_val_to_val(value);
    }
    if let Some(value) = patch.column_gap {
        node.column_gap = utility_val_to_val(value);
    }
    if let Some(value) = &patch.padding {
        node.padding = utility_rect_to_uirect(value);
    }
}

/// Root node for a picker: stable column defaults plus `class` layout.
///
/// `class` is parsed with public [`parse_utility_classes`](beuvy_runtime::parse_utility_classes)
/// and the safe subset (width/min/max-width, height/min-height, gaps,
/// padding) is applied to the root `Node`; it is also forwarded to the
/// trigger `AddButton` where the runtime theme applies it fully.
pub fn picker_root_node(class: Option<&str>) -> Node {
    let mut node = Node {
        flex_direction: FlexDirection::Column,
        ..default()
    };
    if let Some(patch) = parse_panel_patch(class, "picker root") {
        apply_layout_subset(&mut node, &patch);
        node.flex_direction = FlexDirection::Column;
    }
    node
}

/// Hidden absolute panel node with scroll + stable max height.
///
/// `panel_class` uses the same public parse + safe subset as the root, then
/// re-asserts popup invariants (`display: None`, absolute, vertical scroll,
/// bounded `max_height`) so classes add observable width/gap/padding without
/// breaking open/close or placement ownership.
pub fn picker_panel_node(panel_class: Option<&str>, max_height: f32) -> Node {
    let base = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        flex_direction: FlexDirection::Column,
        max_height: Val::Px(max_height),
        ..default()
    };
    let mut node = scroll_container_node(base);
    if let Some(patch) = parse_panel_patch(panel_class, "picker panel") {
        apply_layout_subset(&mut node, &patch);
    }
    node.display = Display::None;
    node.position_type = PositionType::Absolute;
    node.flex_direction = FlexDirection::Column;
    node.max_height = Val::Px(max_height);
    node.overflow = Overflow::scroll_y();
    node
}

/// Sets panel display; the only writer for picker open state.
pub fn set_panel_open(panel_node: &mut Node, open: bool) {
    let next = if open { Display::Flex } else { Display::None };
    if panel_node.display != next {
        panel_node.display = next;
    }
}

/// Writes a button label through `ButtonLabel`, handling both headless
/// `AddText` and materialized `Text` so tests and `UiKitPlugin` both see it.
pub fn write_button_label(
    labels: &Query<&ButtonLabel>,
    add_texts: &mut Query<&mut AddText>,
    texts: &mut Query<&mut Text>,
    button: Entity,
    value: &str,
) {
    let Ok(label) = labels.get(button) else {
        return;
    };
    if let Ok(mut add) = add_texts.get_mut(label.entity) {
        add.text = value.to_string();
    }
    if let Ok(mut text) = texts.get_mut(label.entity) {
        text.0 = value.to_string();
    }
}

/// Formats a month title as `YYYY-MM`.
#[must_use]
pub fn month_title(year: u16, month: u8) -> String {
    format!("{year:04}-{month:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_fallback_prefers_min_then_stable_default() {
        let min = DateValue::from_iso("2024-01-10").unwrap();
        let max = DateValue::from_iso("2024-01-20").unwrap();
        let range = DateRange::new(Some(min), Some(max)).unwrap();
        assert_eq!(resolve_date_initial("bogus", range), min);
        assert_eq!(
            resolve_date_initial("2024-02-01", range),
            max,
            "valid but out-of-range clamps"
        );
        let open = DateRange::unbounded();
        assert_eq!(
            resolve_date_initial("bogus", open).to_iso(),
            FALLBACK_DATE_ISO
        );
    }

    #[test]
    fn time_fallback_prefers_min_then_midnight() {
        let min = TimeValue::from_iso("09:00").unwrap();
        let max = TimeValue::from_iso("10:00").unwrap();
        let range = TimeRange::new(Some(min), Some(max)).unwrap();
        assert_eq!(resolve_time_initial("bogus", range), min);
        assert_eq!(resolve_time_initial("11:00", range), max);
        assert_eq!(
            resolve_time_initial("bogus", TimeRange::unbounded()).to_iso(),
            FALLBACK_TIME_ISO
        );
    }

    #[test]
    fn panel_node_stays_hidden_absolute_scrollable() {
        let node = picker_panel_node(None, DATE_PANEL_MAX_HEIGHT);
        assert_eq!(node.display, Display::None);
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_eq!(node.max_height, Val::Px(DATE_PANEL_MAX_HEIGHT));
        assert_eq!(node.overflow, Overflow::scroll_y());
    }
}

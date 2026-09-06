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
use bevy::ui::BoxShadow;
use core::ops::{Deref, DerefMut};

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

/// Opaque background shared by date and time popups.
///
/// Mirrors the theme popup default (`panel.popup.background`, also the default
/// for the select panel) so declarative page text cannot show through the
/// calendar/stepper. `panel_class` layout patching never clears it; see
/// [`picker_panel_node`].
#[must_use]
pub fn picker_panel_background() -> BackgroundColor {
    BackgroundColor(
        beuvy_runtime::runtime_style_sheet()
            .config()
            .panel
            .popup
            .background
            .to_bevy(),
    )
}

/// Theme popup border shared by date and time popups.
///
/// Reads `panel.popup.border` so the light stylesheet stays the single source
/// of truth; no dark color is hardcoded here. Always re-applied by
/// [`picker_panel_node`] so `panel_class` layout patching cannot clear it.
#[must_use]
pub fn picker_panel_border() -> BorderColor {
    BorderColor::all(
        beuvy_runtime::runtime_style_sheet()
            .config()
            .panel
            .popup
            .border
            .to_bevy(),
    )
}

/// Theme panel radius shared by date and time popups.
///
/// Reuses the existing [`beuvy_runtime::style::panel_radius`] convention so the
/// calendar/stepper matches other elevated surfaces.
#[must_use]
pub fn picker_panel_radius() -> BorderRadius {
    beuvy_runtime::style::panel_radius()
}

/// Theme popup shadow shared by date and time popups.
///
/// Reuses the existing [`beuvy_runtime::style::prompt_shadow`] convention
/// (`panel.popup` shadow) so elevation stays theme-driven.
#[must_use]
pub fn picker_panel_shadow() -> BoxShadow {
    beuvy_runtime::style::prompt_shadow()
}

/// Shared picker panel bundle: hidden absolute scrollable [`Node`] plus opaque
/// theme surface ([`BackgroundColor`], [`BorderColor`], [`BoxShadow`]).
///
/// Derefs to [`Node`] so existing width/gap/padding patching (`flex_direction`,
/// `align_items`, …) keeps working; spawning the bundle inserts all surface
/// components, so date and time popups stay opaque without touching their
/// builders.
#[derive(Bundle, Clone, Debug)]
pub struct PickerPanelBundle {
    /// Layout node with popup invariants re-asserted.
    pub node: Node,
    /// Opaque theme popup background; always re-applied last.
    pub background: BackgroundColor,
    /// Theme popup border color; always re-applied last.
    pub border_color: BorderColor,
    /// Theme popup shadow; always re-applied last.
    pub shadow: BoxShadow,
}

impl Deref for PickerPanelBundle {
    type Target = Node;

    fn deref(&self) -> &Self::Target {
        &self.node
    }
}

impl DerefMut for PickerPanelBundle {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.node
    }
}

/// Hidden absolute panel bundle with scroll + stable max height + theme surface.
///
/// `panel_class` uses the same public parse + safe subset as the root, then
/// re-asserts popup invariants (`display: None`, absolute, vertical scroll,
/// bounded `max_height`, theme border width/radius) so classes add observable
/// width/gap/padding without breaking open/close or placement ownership.
/// Background/border/shadow are always the theme [`picker_panel_background`] /
/// [`picker_panel_border`] / [`picker_panel_shadow`] so classes cannot make
/// the panel transparent or clear its elevated surface.
pub fn picker_panel_node(panel_class: Option<&str>, max_height: f32) -> PickerPanelBundle {
    let base = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        flex_direction: FlexDirection::Column,
        max_height: Val::Px(max_height),
        border: beuvy_runtime::style::regular_border(),
        border_radius: picker_panel_radius(),
        ..default()
    };
    let mut node = scroll_container_node(base);
    node.border = beuvy_runtime::style::regular_border();
    node.border_radius = picker_panel_radius();
    if let Some(patch) = parse_panel_patch(panel_class, "picker panel") {
        apply_layout_subset(&mut node, &patch);
    }
    node.display = Display::None;
    node.position_type = PositionType::Absolute;
    node.flex_direction = FlexDirection::Column;
    node.max_height = Val::Px(max_height);
    node.overflow = Overflow::scroll_y();
    node.border = beuvy_runtime::style::regular_border();
    node.border_radius = picker_panel_radius();
    PickerPanelBundle {
        node,
        background: picker_panel_background(),
        border_color: picker_panel_border(),
        shadow: picker_panel_shadow(),
    }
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
        let panel = picker_panel_node(None, DATE_PANEL_MAX_HEIGHT);
        assert_eq!(panel.display, Display::None);
        assert_eq!(panel.position_type, PositionType::Absolute);
        assert_eq!(panel.flex_direction, FlexDirection::Column);
        assert_eq!(panel.max_height, Val::Px(DATE_PANEL_MAX_HEIGHT));
        assert_eq!(panel.overflow, Overflow::scroll_y());
        assert_ne!(panel.background.0, Color::NONE);
        assert!(
            panel.background.0.to_srgba().alpha > 0.9,
            "picker panel must stay visibly opaque"
        );
        assert_eq!(
            panel.node.border,
            beuvy_runtime::style::regular_border(),
            "picker panel keeps the theme border width"
        );
        assert_eq!(
            panel.node.border_radius,
            picker_panel_radius(),
            "picker panel keeps the theme panel radius"
        );
        assert_eq!(panel.border_color, picker_panel_border());
        assert_eq!(panel.shadow, picker_panel_shadow());
    }

    #[test]
    fn panel_background_is_exactly_opaque_white_in_default_light_theme() {
        let background = picker_panel_background();
        assert_eq!(
            background.0,
            Color::srgba_u8(255, 255, 255, 255),
            "built-in light popup must be exactly opaque white"
        );
        assert_eq!(
            background.0.to_srgba().alpha,
            1.0,
            "built-in light popup alpha must be 1.0"
        );
        let config_background = beuvy_runtime::runtime_style_sheet()
            .config()
            .panel
            .popup
            .background
            .to_bevy();
        assert_eq!(
            config_background,
            Color::srgba_u8(255, 255, 255, 255),
            "light stylesheet must override popup background to opaque white"
        );
        assert_eq!(background.0, config_background);
    }

    #[test]
    fn panel_background_matches_opaque_theme_popup() {
        let background = picker_panel_background();
        assert_ne!(background.0, Color::NONE);
        assert!(
            background.0.to_srgba().alpha > 0.9,
            "theme popup background must be visibly opaque"
        );
        let expected = beuvy_runtime::runtime_style_sheet()
            .config()
            .panel
            .popup
            .background
            .to_bevy();
        assert_eq!(background.0, expected);
    }

    #[test]
    fn panel_node_retains_opaque_background_with_panel_class() {
        let panel = picker_panel_node(Some("w-[320px] gap-[18px]"), DATE_PANEL_MAX_HEIGHT);
        assert_eq!(panel.width, Val::Px(320.0));
        assert_eq!(panel.display, Display::None);
        assert_eq!(panel.position_type, PositionType::Absolute);
        assert_eq!(panel.flex_direction, FlexDirection::Column);
        assert_eq!(panel.max_height, Val::Px(DATE_PANEL_MAX_HEIGHT));
        assert_eq!(panel.overflow, Overflow::scroll_y());
        assert_ne!(panel.background.0, Color::NONE);
        assert!(
            panel.background.0.to_srgba().alpha > 0.9,
            "panel_class must not clear the opaque background"
        );
        assert_eq!(panel.background.0, picker_panel_background().0);
        assert_eq!(
            panel.background.0,
            Color::srgba_u8(255, 255, 255, 255),
            "panel_class must keep the exactly opaque white surface"
        );
        assert_eq!(panel.border_color, picker_panel_border());
        assert_eq!(
            panel.node.border,
            beuvy_runtime::style::regular_border(),
            "panel_class must keep the theme border width"
        );
        assert_eq!(
            panel.node.border_radius,
            picker_panel_radius(),
            "panel_class must keep the theme panel radius"
        );
        assert_eq!(panel.shadow, picker_panel_shadow());
    }

    #[test]
    fn panel_bundle_supports_time_mutation_and_nested_spawn() {
        let mut panel = picker_panel_node(None, TIME_PANEL_MAX_HEIGHT);
        panel.flex_direction = FlexDirection::Row;
        panel.align_items = AlignItems::Center;
        assert_eq!(panel.flex_direction, FlexDirection::Row);
        assert_ne!(panel.background.0, Color::NONE);
        let mut world = World::new();
        let entity = world.spawn((panel.clone(), Visibility::Visible)).id();
        assert!(world.get::<Node>(entity).is_some());
        let background = world
            .get::<BackgroundColor>(entity)
            .expect("nested panel bundle keeps background");
        assert_ne!(background.0, Color::NONE);
        assert!(background.0.to_srgba().alpha > 0.9);
        let border_color = world
            .get::<BorderColor>(entity)
            .expect("nested panel bundle keeps border color");
        assert_eq!(*border_color, picker_panel_border());
        world
            .get::<BoxShadow>(entity)
            .expect("nested panel bundle keeps shadow");
    }
}

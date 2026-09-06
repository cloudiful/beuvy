//! Date picker model: builders, typed state, messages, markers.
use super::shared::resolve_date_initial;
use crate::{CalendarMonth, DateRange, DateValue};
use bevy::prelude::*;

/// Declarative request to materialize a date picker.
#[derive(Component, Debug, Clone)]
pub struct AddDatePicker {
    /// Form name echoed in messages.
    pub name: String,
    /// Initial `YYYY-MM-DD`; invalid falls back to `range.min` else `2000-01-01`.
    pub value: String,
    /// Bounds; outside cells are disabled.
    pub range: DateRange,
    /// Root utility classes: safe layout subset applied to the root `Node`
    /// (width/gaps/padding) and fully forwarded to the trigger `AddButton`.
    pub class: Option<String>,
    /// Popup utility classes: safe layout subset applied to the panel `Node`
    /// (width/gaps/padding); popup invariants stay owner-managed.
    pub panel_class: Option<String>,
}

impl Default for AddDatePicker {
    fn default() -> Self {
        Self {
            name: String::new(),
            value: "2000-01-01".to_string(),
            range: DateRange::unbounded(),
            class: None,
            panel_class: None,
        }
    }
}

impl AddDatePicker {
    /// Creates a builder with name and ISO value.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            ..Self::default()
        }
    }
    /// Sets the allowed range.
    pub fn with_range(mut self, range: DateRange) -> Self {
        self.range = range;
        self
    }
    /// Sets root classes.
    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }
    /// Sets popup classes.
    pub fn with_panel_class(mut self, class: impl Into<String>) -> Self {
        self.panel_class = Some(class.into());
        self
    }
    /// Typed initial value after fallback + clamp.
    #[must_use]
    pub fn resolved_value(&self) -> DateValue {
        resolve_date_initial(&self.value, self.range)
    }
}

/// Typed runtime date picker; owns open/display/focus.
#[derive(Component, Debug, Clone)]
pub struct DatePicker {
    /// Form name.
    pub name: String,
    /// Current value.
    pub value: DateValue,
    /// Bounds.
    pub range: DateRange,
    /// Visible month grid.
    pub visible_month: CalendarMonth,
    /// Trigger button.
    pub trigger: Entity,
    /// Hidden popup.
    pub panel: Entity,
    /// Open flag mirrored to `Node.display`.
    pub open: bool,
}

/// Typed message sent when a day cell is selected.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct DatePickerValueChangedMessage {
    /// Picker root.
    pub entity: Entity,
    /// Form name.
    pub name: String,
    /// New value.
    pub value: DateValue,
}

/// Trigger marker.
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerTrigger {
    /// Owning root.
    pub picker: Entity,
}
/// Panel marker.
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerPanel {
    /// Owning root.
    pub picker: Entity,
}
/// Day cell marker; `cell` is 0..42 Monday-first index.
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerDayButton {
    /// Owning root.
    pub picker: Entity,
    /// Cell index.
    pub cell: u8,
}
/// Nav marker; `delta` -1 previous, +1 next.
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerNavButton {
    /// Owning root.
    pub picker: Entity,
    /// Direction.
    pub delta: i8,
}
/// Month title marker.
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerMonthLabel {
    /// Owning root.
    pub picker: Entity,
}
/// Monday-first weekday header labels (`Mon`..`Sun`).
pub const WEEKDAY_LABELS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
/// Header row marker (prev/title/next container).
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerHeader {
    /// Owning root.
    pub picker: Entity,
}
/// Day grid marker (7-column container for the 42 cells).
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerGrid {
    /// Owning root.
    pub picker: Entity,
}
/// Weekday header row marker (Monday-first `Mon`..`Sun`, non-pickable).
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerWeekdayRow {
    /// Owning root.
    pub picker: Entity,
}
/// Weekday label marker; `weekday` is 0..7 Monday-first index.
#[derive(Component, Debug, Clone, Copy)]
pub struct DatePickerWeekdayLabel {
    /// Owning root.
    pub picker: Entity,
    /// Weekday index.
    pub weekday: u8,
}

/// Maps a Monday-first cell index to a typed date, if inside the month.
///
/// Out-of-range indices (`>= 42`) safely return `None`.
#[must_use]
pub fn date_for_cell(month: CalendarMonth, cell: u8) -> Option<DateValue> {
    let day = month.cells().get(usize::from(cell)).copied().flatten()?;
    DateValue::new(month.year(), month.month(), day).ok()
}

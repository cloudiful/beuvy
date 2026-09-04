//! Time picker model: builders, typed state, messages, markers.
use super::shared::resolve_time_initial;
use crate::{TimeRange, TimeStep, TimeValue};
use bevy::prelude::*;

/// Declarative request to materialize a time picker.
#[derive(Component, Debug, Clone)]
pub struct AddTimePicker {
    /// Form name echoed in messages.
    pub name: String,
    /// Initial time (`HH:MM`/`HH:MM:SS[.mmm]`); invalid falls back deterministically.
    pub value: String,
    /// Bounds; stepping outside is disabled.
    pub range: TimeRange,
    /// Midnight-aligned step reused for previous/next.
    pub step: TimeStep,
    /// Root utility classes: safe layout subset applied to the root `Node`
    /// (width/gaps/padding) and fully forwarded to the trigger `AddButton`.
    pub class: Option<String>,
    /// Popup utility classes: safe layout subset applied to the panel `Node`
    /// (width/gaps/padding); popup invariants stay owner-managed.
    pub panel_class: Option<String>,
}

impl Default for AddTimePicker {
    fn default() -> Self {
        Self {
            name: String::new(),
            value: "00:00".to_string(),
            range: TimeRange::unbounded(),
            step: TimeStep::default(),
            class: None,
            panel_class: None,
        }
    }
}

impl AddTimePicker {
    /// Creates a builder with name and ISO value.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            ..Self::default()
        }
    }
    /// Sets the allowed range.
    pub fn with_range(mut self, range: TimeRange) -> Self {
        self.range = range;
        self
    }
    /// Sets the stepping.
    pub fn with_step(mut self, step: TimeStep) -> Self {
        self.step = step;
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
    pub fn resolved_value(&self) -> TimeValue {
        resolve_time_initial(&self.value, self.range)
    }
}

/// Typed runtime time picker; owns open/display/focus.
#[derive(Component, Debug, Clone)]
pub struct TimePicker {
    /// Form name.
    pub name: String,
    /// Current value.
    pub value: TimeValue,
    /// Bounds.
    pub range: TimeRange,
    /// Step for previous/next.
    pub step: TimeStep,
    /// Trigger button.
    pub trigger: Entity,
    /// Hidden popup.
    pub panel: Entity,
    /// Open flag mirrored to `Node.display`.
    pub open: bool,
}

/// Typed message sent when the stepper changes the value.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct TimePickerValueChangedMessage {
    /// Picker root.
    pub entity: Entity,
    /// Form name.
    pub name: String,
    /// New value.
    pub value: TimeValue,
}

/// Trigger marker.
#[derive(Component, Debug, Clone, Copy)]
pub struct TimePickerTrigger {
    /// Owning root.
    pub picker: Entity,
}
/// Panel marker.
#[derive(Component, Debug, Clone, Copy)]
pub struct TimePickerPanel {
    /// Owning root.
    pub picker: Entity,
}
/// Stepper marker; `delta` -1 previous, +1 next.
#[derive(Component, Debug, Clone, Copy)]
pub struct TimePickerStepButton {
    /// Owning root.
    pub picker: Entity,
    /// Direction.
    pub delta: i8,
}
/// Current-time label marker.
#[derive(Component, Debug, Clone, Copy)]
pub struct TimePickerValueLabel {
    /// Owning root.
    pub picker: Entity,
}

/// Whether stepping by `delta` stays inside `range`.
///
/// Reuses [`TimeStep::previous`]/[`TimeStep::next`] plus
/// [`TimeRange::contains`]; saturated (no-op) steps count as disabled.
#[must_use]
pub fn can_step(value: TimeValue, range: TimeRange, step: TimeStep, delta: i8) -> bool {
    let next = if delta < 0 {
        step.previous(value)
    } else {
        step.next(value)
    };
    next != value && range.contains(next)
}

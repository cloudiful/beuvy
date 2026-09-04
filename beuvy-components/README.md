# beuvy-components

`beuvy-components` is the high-level composite components crate for Beuvy:
strict date/time values plus a runtime-backed date/time picker foundation.

Dependency direction: `beuvy-runtime <- beuvy-components`. This crate never
depends on `beuvy` (the declarative layer); only `beuvy -> beuvy-components`
is allowed.

## Domain foundations

- `DateValue`: strict `YYYY-MM-DD`, year `1..=9999`, leap-aware.
- `TimeValue`: strict 24-hour `HH:MM` / `HH:MM:SS` / `HH:MM:SS.mmm`.
- `CalendarMonth` / `Weekday` / `DateRange`: Monday-first navigation, fixed
  6x7 `cells()` grid, optional min/max with `contains` / `clamp`.
- `TimeRange` / `TimeStep`: optional min/max with `contains` / `clamp`, and a
  midnight-aligned step reused for previous/next (no hand-rolled millis).

## Picker usage

```rust
use bevy::prelude::*;
use beuvy_runtime::UiKitPlugin;
use beuvy_components::{AddDatePicker, AddTimePicker, PickerPlugin};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, UiKitPlugin, PickerPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(AddDatePicker::new("dob", "2024-01-15"));
    commands.spawn(AddTimePicker::new("alarm", "09:30"));
}
```

Builders take string values but runtime state is typed: `DatePicker.value`
is a `DateValue`, `TimePicker.value` is a `TimeValue`. Invalid initials fall
back to `range.min()` else `2000-01-01` / `00:00`, then clamp to the range.
Use `with_range`, `with_step` (time only), `with_class`, `with_panel_class`.

The date popup renders a header row (`prev/title/next`) plus a 7-column
grid holding the 42 Monday-first cells; the time popup renders a
`prev/label/next` row. Month titles and time values use runtime `AddText`
with `Pickable::IGNORE`, so header clicks never count as foreign closes.

Value changes are typed messages: `DatePickerValueChangedMessage` carries a
`DateValue`, `TimePickerValueChangedMessage` carries a `TimeValue`. Both
include the picker root entity and form name. Date trigger labels re-sync
from state on every change, including direct host mutation.

## Plugin order and ownership contract

- Add `UiKitPlugin` before `PickerPlugin` (or `DatePickerPlugin` /
  `TimePickerPlugin` for single surfaces) for full `Button`/`Text`
  materialization. Picker plugins auto-add `PopupPlugin` / `ButtonPlugin`
  when missing (guarded by `is_plugin_added`) and register `UiBuildPending`;
  they never reimplement placement. `PickerPlugin` may be combined with
  singles in any order: present singles are skipped so click/sync systems
  are never registered twice.
- Each picker materializes a trigger `AddButton` plus a hidden absolute popup
  (`PopupPanel::new(trigger)`, `ScrollPosition` + `MouseWheelScroll`,
  `GlobalZIndex(20)`, max height 300 for dates / 180 for times, scrollable).
  `class` applies the safe layout subset (width/gaps/padding) to the root
  `Node` and is fully forwarded to the trigger `AddButton`; `panel_class`
  applies the same subset to the panel `Node` while popup invariants
  (`display`, absolute, scroll, bounded `max_height`) are re-asserted.
  Invalid classes warn and keep stable defaults.
- The picker owns open state: only it writes panel `Node.display` and trigger
  `ActiveButton`. Opening a trigger closes all other date/time pickers.
  Day/stepper buttons update value + label + message, outside clicks close
  both types, `Escape` (`just_pressed`) closes and restores trigger focus
  via `InputFocus`. Trigger, panel-internal buttons, and ignored labels never
  count as foreign clicks. `ScrollPosition` is never reset.

## Scope boundaries

No datetime aggregation, timezone, 12-hour clock, declarative parser, or
theme-token overhaul. Focus is trigger-owned (no focus trap); keyboard is
`Escape` to close only.

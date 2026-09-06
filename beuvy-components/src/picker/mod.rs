//! Runtime-backed picker foundation: date and time popups.
//!
//! Hosts must add [`UiKitPlugin`](beuvy_runtime::UiKitPlugin) before any picker
//! plugin for full `Button`/`Text` materialization. Picker plugins auto-add
//! [`PopupPlugin`] and [`ButtonPlugin`] when missing (guarded by
//! [`is_plugin_added`](bevy::prelude::App::is_plugin_added)) so headless tests
//! can run on `MinimalPlugins`; they never touch placement, scroll offsets,
//! or theme tokens owned by `beuvy-runtime`.

mod date_build;
mod date_empty_cells;
mod date_picker;
mod date_systems;
mod shared;
mod time_build;
mod time_picker;
mod time_systems;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_date;
#[cfg(test)]
mod tests_empty_cells;
#[cfg(test)]
mod tests_regression;
#[cfg(test)]
mod tests_time;

pub use date_picker::{
    AddDatePicker, DatePicker, DatePickerDayButton, DatePickerGrid, DatePickerHeader,
    DatePickerMonthLabel, DatePickerNavButton, DatePickerPanel, DatePickerTrigger,
    DatePickerValueChangedMessage, date_for_cell,
};
pub use shared::{
    DATE_PANEL_MAX_HEIGHT, FALLBACK_DATE_ISO, FALLBACK_TIME_ISO, PICKER_PANEL_Z,
    TIME_PANEL_MAX_HEIGHT,
};
pub use time_picker::{
    AddTimePicker, TimePicker, TimePickerPanel, TimePickerStepButton, TimePickerTrigger,
    TimePickerValueChangedMessage, TimePickerValueLabel, can_step,
};

use beuvy_runtime::build_pending::UiBuildPending;
use beuvy_runtime::button::{ButtonPlugin, ButtonSet};
use beuvy_runtime::popup::PopupPlugin;
use bevy::prelude::*;

fn ensure_picker_deps(app: &mut App) {
    if !app.is_plugin_added::<PopupPlugin>() {
        app.add_plugins(PopupPlugin);
    }
    if !app.is_plugin_added::<ButtonPlugin>() {
        app.add_plugins(ButtonPlugin::default());
    }
}

/// Date-only picker plugin (trigger + hidden calendar popup).
///
/// Skips date systems when [`PickerPlugin`] is already present so combined
/// and single plugins never double-register click/sync systems.
pub struct DatePickerPlugin;

impl Plugin for DatePickerPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<PickerPlugin>() {
            return;
        }
        ensure_picker_deps(app);
        app.add_message::<Pointer<Click>>()
            .add_message::<DatePickerValueChangedMessage>()
            .register_required_components::<AddDatePicker, UiBuildPending>()
            .add_systems(Update, date_build::add_date_picker)
            .add_systems(
                Update,
                (
                    date_systems::handle_date_picker_clicks,
                    date_systems::close_date_pickers_on_foreign_click,
                    date_systems::close_date_pickers_on_escape,
                    date_systems::sync_date_picker_state.after(ButtonSet::Build),
                ),
            )
            .add_systems(PostUpdate, date_empty_cells::sync_empty_day_cell_styles);
    }
}

/// Time-only picker plugin (trigger + hidden stepper popup).
///
/// Skips time systems when [`PickerPlugin`] is already present.
pub struct TimePickerPlugin;

impl Plugin for TimePickerPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<PickerPlugin>() {
            return;
        }
        ensure_picker_deps(app);
        app.add_message::<Pointer<Click>>()
            .add_message::<TimePickerValueChangedMessage>()
            .register_required_components::<AddTimePicker, UiBuildPending>()
            .add_systems(Update, time_build::add_time_picker)
            .add_systems(
                Update,
                (
                    time_systems::handle_time_picker_clicks,
                    time_systems::close_time_pickers_on_foreign_click,
                    time_systems::close_time_pickers_on_escape,
                    time_systems::sync_time_picker_state.after(ButtonSet::Build),
                ),
            );
    }
}

/// Combined date + time picker plugin. Prefer this in apps.
///
/// May be combined with single plugins in any order: already-present singles
/// are skipped via `is_plugin_added` so systems are never registered twice.
pub struct PickerPlugin;

impl Plugin for PickerPlugin {
    fn build(&self, app: &mut App) {
        ensure_picker_deps(app);
        app.add_message::<Pointer<Click>>()
            .add_message::<DatePickerValueChangedMessage>()
            .add_message::<TimePickerValueChangedMessage>();
        if !app.is_plugin_added::<DatePickerPlugin>() {
            app.register_required_components::<AddDatePicker, UiBuildPending>()
                .add_systems(Update, date_build::add_date_picker)
                .add_systems(
                    Update,
                    (
                        date_systems::handle_date_picker_clicks,
                        date_systems::close_date_pickers_on_foreign_click,
                        date_systems::close_date_pickers_on_escape,
                        date_systems::sync_date_picker_state.after(ButtonSet::Build),
                    ),
                )
                .add_systems(PostUpdate, date_empty_cells::sync_empty_day_cell_styles);
        }
        if !app.is_plugin_added::<TimePickerPlugin>() {
            app.register_required_components::<AddTimePicker, UiBuildPending>()
                .add_systems(Update, time_build::add_time_picker)
                .add_systems(
                    Update,
                    (
                        time_systems::handle_time_picker_clicks,
                        time_systems::close_time_pickers_on_foreign_click,
                        time_systems::close_time_pickers_on_escape,
                        time_systems::sync_time_picker_state.after(ButtonSet::Build),
                    ),
                );
        }
    }
}

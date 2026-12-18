//! Time picker interaction: clicks, outside-close, Escape, sync.
use super::date_picker::DatePicker;
use super::shared::{set_panel_open, write_button_label};
use super::time_picker::{
    TimePicker, TimePickerStepButton, TimePickerTrigger, TimePickerValueChangedMessage,
    TimePickerValueLabel, can_step,
};
use beuvy_runtime::button::{
    ActiveButton, ButtonClickMessage, ButtonLabel, DisabledButton, sync_button_active_state,
};
use beuvy_runtime::text::AddText;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;

/// Handles trigger/stepper clicks from [`ButtonClickMessage`].
#[allow(clippy::too_many_arguments)]
pub fn handle_time_picker_clicks(
    mut commands: Commands,
    mut clicks: MessageReader<ButtonClickMessage>,
    triggers: Query<&TimePickerTrigger>,
    steps: Query<(&TimePickerStepButton, Has<DisabledButton>)>,
    mut pickers: Query<&mut TimePicker>,
    mut date_pickers: Query<&mut DatePicker>,
    mut nodes: Query<&mut Node>,
    labels: Query<&ButtonLabel>,
    mut adds: Query<&mut AddText>,
    mut texts: Query<&mut Text>,
    mut changes: MessageWriter<TimePickerValueChangedMessage>,
) {
    for click in clicks.read() {
        if let Ok(trigger) = triggers.get(click.entity) {
            let (opened, keep_trigger) = {
                let Ok(mut picker) = pickers.get_mut(trigger.picker) else {
                    continue;
                };
                picker.open = !picker.open;
                let open = picker.open;
                let keep = picker.trigger;
                if let Ok(mut node) = nodes.get_mut(picker.panel) {
                    set_panel_open(&mut node, open);
                }
                sync_button_active_state(&mut commands, picker.trigger, open);
                (open, keep)
            };
            if opened {
                for mut other in pickers.iter_mut() {
                    if other.trigger == keep_trigger || !other.open {
                        continue;
                    }
                    other.open = false;
                    if let Ok(mut node) = nodes.get_mut(other.panel) {
                        set_panel_open(&mut node, false);
                    }
                    sync_button_active_state(&mut commands, other.trigger, false);
                }
                for mut other in date_pickers.iter_mut() {
                    if !other.open {
                        continue;
                    }
                    other.open = false;
                    if let Ok(mut node) = nodes.get_mut(other.panel) {
                        set_panel_open(&mut node, false);
                    }
                    sync_button_active_state(&mut commands, other.trigger, false);
                }
            }
        } else if let Ok((step, disabled)) = steps.get(click.entity) {
            if disabled {
                continue;
            }
            let Ok(mut picker) = pickers.get_mut(step.picker) else {
                continue;
            };
            let next = if step.delta < 0 {
                picker.step.previous(picker.value)
            } else {
                picker.step.next(picker.value)
            };
            if next == picker.value || !picker.range.contains(next) {
                continue;
            }
            let (entity, name) = (step.picker, picker.name.clone());
            picker.value = next;
            write_button_label(
                &labels,
                &mut adds,
                &mut texts,
                picker.trigger,
                &next.to_iso(),
            );
            changes.write(TimePickerValueChangedMessage {
                entity,
                name,
                value: next,
            });
        }
    }
}

/// Closes time and date pickers on clicks outside owned surfaces.
#[allow(clippy::too_many_arguments)]
pub fn close_time_pickers_on_foreign_click(
    stack: Option<Res<beuvy_runtime::overlay::OverlayStack>>,
    mut commands: Commands,
    mut clicks: MessageReader<PointerClick>,
    triggers: Query<(), With<TimePickerTrigger>>,
    steps: Query<(), With<TimePickerStepButton>>,
    value_labels: Query<(), With<TimePickerValueLabel>>,
    panels: Query<(), With<super::time_picker::TimePickerPanel>>,
    date_triggers: Query<(), With<super::date_picker::DatePickerTrigger>>,
    date_navs: Query<(), With<super::date_picker::DatePickerNavButton>>,
    date_days: Query<(), With<super::date_picker::DatePickerDayButton>>,
    date_labels: Query<(), With<super::date_picker::DatePickerMonthLabel>>,
    date_panels: Query<(), With<super::date_picker::DatePickerPanel>>,
    mut pickers: Query<&mut TimePicker>,
    mut date_pickers: Query<&mut DatePicker>,
    mut nodes: Query<&mut Node>,
) {
    let Some(click) = clicks.read().last() else {
        return;
    };
    if triggers.contains(click.entity)
        || steps.contains(click.entity)
        || value_labels.contains(click.entity)
        || panels.contains(click.entity)
        || date_triggers.contains(click.entity)
        || date_navs.contains(click.entity)
        || date_days.contains(click.entity)
        || date_labels.contains(click.entity)
        || date_panels.contains(click.entity)
    {
        return;
    }
    for mut picker in &mut pickers {
        if !picker.open
            || stack
                .as_deref()
                .is_some_and(|s| !s.allows_popup_dismiss(picker.panel))
        {
            continue;
        }
        picker.open = false;
        if let Ok(mut node) = nodes.get_mut(picker.panel) {
            set_panel_open(&mut node, false);
        }
        sync_button_active_state(&mut commands, picker.trigger, false);
    }
    for mut picker in &mut date_pickers {
        if !picker.open
            || stack
                .as_deref()
                .is_some_and(|s| !s.allows_popup_dismiss(picker.panel))
        {
            continue;
        }
        picker.open = false;
        if let Ok(mut node) = nodes.get_mut(picker.panel) {
            set_panel_open(&mut node, false);
        }
        sync_button_active_state(&mut commands, picker.trigger, false);
    }
}

/// Closes time and date pickers on Escape and restores trigger focus.
#[allow(clippy::too_many_arguments)]
pub fn close_time_pickers_on_escape(
    stack: Option<Res<beuvy_runtime::overlay::OverlayStack>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut pickers: Query<&mut TimePicker>,
    mut date_pickers: Query<&mut DatePicker>,
    mut nodes: Query<&mut Node>,
    mut commands: Commands,
) {
    if !stack.as_deref().map_or_else(
        || {
            keys.as_deref()
                .is_some_and(|k| k.just_pressed(KeyCode::Escape))
        },
        |s| s.popup_cancel_target().is_some(),
    ) {
        return;
    }
    for mut picker in &mut pickers {
        if !picker.open
            || stack
                .as_deref()
                .is_some_and(|s| !s.allows_popup_dismiss(picker.panel))
        {
            continue;
        }
        picker.open = false;
        if let Ok(mut node) = nodes.get_mut(picker.panel) {
            set_panel_open(&mut node, false);
        }
        sync_button_active_state(&mut commands, picker.trigger, false);
        if let Some(focus) = focus.as_deref_mut() {
            focus.set(picker.trigger, FocusCause::Navigated);
        }
    }
    for mut picker in &mut date_pickers {
        if !picker.open
            || stack
                .as_deref()
                .is_some_and(|s| !s.allows_popup_dismiss(picker.panel))
        {
            continue;
        }
        picker.open = false;
        if let Ok(mut node) = nodes.get_mut(picker.panel) {
            set_panel_open(&mut node, false);
        }
        sync_button_active_state(&mut commands, picker.trigger, false);
        if let Some(focus) = focus.as_deref_mut() {
            focus.set(picker.trigger, FocusCause::Navigated);
        }
    }
}

/// Syncs display/active/value label/stepper disabled state.
#[allow(clippy::too_many_arguments)]
pub fn sync_time_picker_state(
    mut commands: Commands,
    pickers: Query<(Entity, &TimePicker), Changed<TimePicker>>,
    mut nodes: Query<&mut Node>,
    labels: Query<&ButtonLabel>,
    mut adds: Query<&mut AddText>,
    mut texts: Query<&mut Text>,
    steps: Query<(Entity, &TimePickerStepButton)>,
    values: Query<(Entity, &TimePickerValueLabel)>,
    disabled: Query<Has<DisabledButton>>,
    active: Query<Has<ActiveButton>>,
) {
    for (root, picker) in &pickers {
        if let Ok(mut node) = nodes.get_mut(picker.panel) {
            set_panel_open(&mut node, picker.open);
        }
        if active.get(picker.trigger).unwrap_or(false) != picker.open {
            sync_button_active_state(&mut commands, picker.trigger, picker.open);
        }
        let iso = picker.value.to_iso();
        for (entity, marker) in &values {
            if marker.picker != root {
                continue;
            }
            if let Ok(mut add) = adds.get_mut(entity) {
                if add.text != iso {
                    add.text = iso.clone();
                }
            }
            if let Ok(mut text) = texts.get_mut(entity) {
                if text.0 != iso {
                    text.0 = iso.clone();
                }
            }
        }
        for (entity, marker) in &steps {
            if marker.picker != root {
                continue;
            }
            let can_move = can_step(picker.value, picker.range, picker.step, marker.delta);
            if disabled.get(entity).unwrap_or(false) == !can_move {
                continue;
            }
            if let Ok(mut ec) = commands.get_entity(entity) {
                if can_move {
                    ec.try_remove::<DisabledButton>();
                } else {
                    ec.try_insert(DisabledButton);
                }
            }
        }
        write_button_label(&labels, &mut adds, &mut texts, picker.trigger, &iso);
    }
}

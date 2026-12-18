//! Date picker interaction: clicks, outside-close, Escape, sync.
use super::date_empty_cells::{default_day_visual_styles, empty_day_visual_styles};
use super::date_picker::{
    DatePicker, DatePickerDayButton, DatePickerMonthLabel, DatePickerNavButton, DatePickerPanel,
    DatePickerTrigger, DatePickerValueChangedMessage, date_for_cell,
};
use super::shared::{month_title, set_panel_open, sync_day_cell_node_layout, write_button_label};
use super::time_picker::TimePicker;
use beuvy_runtime::button::{
    ActiveButton, ButtonClickMessage, ButtonLabel, DisabledButton, sync_button_active_state,
};
use beuvy_runtime::interaction_style::{UiDisabled, UiStateVisualStyles};
use beuvy_runtime::text::AddText;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::picking::Pickable;
use bevy::prelude::*;

/// Handles trigger/nav/day clicks from [`ButtonClickMessage`].
#[allow(clippy::too_many_arguments)]
pub fn handle_date_picker_clicks(
    mut commands: Commands,
    mut clicks: MessageReader<ButtonClickMessage>,
    triggers: Query<&DatePickerTrigger>,
    navs: Query<(&DatePickerNavButton, Has<DisabledButton>)>,
    days: Query<(&DatePickerDayButton, Has<DisabledButton>)>,
    mut pickers: Query<&mut DatePicker>,
    mut time_pickers: Query<&mut TimePicker>,
    mut nodes: Query<&mut Node>,
    labels: Query<&ButtonLabel>,
    mut adds: Query<&mut AddText>,
    mut texts: Query<&mut Text>,
    mut changes: MessageWriter<DatePickerValueChangedMessage>,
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
                for mut other in time_pickers.iter_mut() {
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
        } else if let Ok((nav, disabled)) = navs.get(click.entity) {
            if disabled {
                continue;
            }
            let Ok(mut picker) = pickers.get_mut(nav.picker) else {
                continue;
            };
            let next = if nav.delta < 0 {
                picker.visible_month.previous()
            } else {
                picker.visible_month.next()
            };
            if let Some(month) = next {
                picker.visible_month = month;
            }
        } else if let Ok((day, disabled)) = days.get(click.entity) {
            if disabled {
                continue;
            }
            let Ok(mut picker) = pickers.get_mut(day.picker) else {
                continue;
            };
            let Some(date) = date_for_cell(picker.visible_month, day.cell) else {
                continue;
            };
            if !picker.range.contains(date) || picker.value == date {
                continue;
            }
            let (entity, name) = (day.picker, picker.name.clone());
            picker.value = date;
            write_button_label(
                &labels,
                &mut adds,
                &mut texts,
                picker.trigger,
                &date.to_iso(),
            );
            changes.write(DatePickerValueChangedMessage {
                entity,
                name,
                value: date,
            });
        }
    }
}

/// Closes date and time pickers on clicks outside owned surfaces.
#[allow(clippy::too_many_arguments)]
pub fn close_date_pickers_on_foreign_click(
    stack: Option<Res<beuvy_runtime::overlay::OverlayStack>>,
    mut commands: Commands,
    mut clicks: MessageReader<PointerClick>,
    triggers: Query<(), With<DatePickerTrigger>>,
    navs: Query<(), With<DatePickerNavButton>>,
    days: Query<(), With<DatePickerDayButton>>,
    month_labels: Query<(), With<DatePickerMonthLabel>>,
    panels: Query<(), With<DatePickerPanel>>,
    time_triggers: Query<(), With<super::time_picker::TimePickerTrigger>>,
    time_steps: Query<(), With<super::time_picker::TimePickerStepButton>>,
    time_labels: Query<(), With<super::time_picker::TimePickerValueLabel>>,
    time_panels: Query<(), With<super::time_picker::TimePickerPanel>>,
    mut pickers: Query<&mut DatePicker>,
    mut time_pickers: Query<&mut TimePicker>,
    mut nodes: Query<&mut Node>,
) {
    let Some(click) = clicks.read().last() else {
        return;
    };
    if triggers.contains(click.entity)
        || navs.contains(click.entity)
        || days.contains(click.entity)
        || month_labels.contains(click.entity)
        || panels.contains(click.entity)
        || time_triggers.contains(click.entity)
        || time_steps.contains(click.entity)
        || time_labels.contains(click.entity)
        || time_panels.contains(click.entity)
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
    for mut picker in &mut time_pickers {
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

/// Closes date and time pickers on Escape and restores trigger focus.
#[allow(clippy::too_many_arguments)]
pub fn close_date_pickers_on_escape(
    stack: Option<Res<beuvy_runtime::overlay::OverlayStack>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut pickers: Query<&mut DatePicker>,
    mut time_pickers: Query<&mut TimePicker>,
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
    for mut picker in &mut time_pickers {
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

/// Syncs display/active/title/day cells/trigger label from state.
#[allow(clippy::too_many_arguments)]
pub fn sync_date_picker_state(
    mut commands: Commands,
    pickers: Query<(Entity, &DatePicker), Changed<DatePicker>>,
    mut nodes: Query<&mut Node>,
    labels: Query<&ButtonLabel>,
    mut adds: Query<&mut AddText>,
    mut texts: Query<&mut Text>,
    days: Query<(Entity, &DatePickerDayButton)>,
    navs: Query<(Entity, &DatePickerNavButton)>,
    titles: Query<(Entity, &DatePickerMonthLabel)>,
    active: Query<Has<ActiveButton>>,
) {
    for (root, picker) in &pickers {
        if let Ok(mut node) = nodes.get_mut(picker.panel) {
            set_panel_open(&mut node, picker.open);
        }
        if active.get(picker.trigger).unwrap_or(false) != picker.open {
            sync_button_active_state(&mut commands, picker.trigger, picker.open);
        }
        let title = month_title(picker.visible_month.year(), picker.visible_month.month());
        for (entity, marker) in &titles {
            if marker.picker != root {
                continue;
            }
            if let Ok(mut add) = adds.get_mut(entity) {
                if add.text != title {
                    add.text = title.clone();
                }
            }
            if let Ok(mut text) = texts.get_mut(entity) {
                if text.0 != title {
                    text.0 = title.clone();
                }
            }
        }
        write_button_label(
            &labels,
            &mut adds,
            &mut texts,
            picker.trigger,
            &picker.value.to_iso(),
        );
        for (entity, marker) in &days {
            if marker.picker != root {
                continue;
            }
            let empty = date_for_cell(picker.visible_month, marker.cell).is_none();
            let (label, want_disabled, selected) =
                match date_for_cell(picker.visible_month, marker.cell) {
                    None => (String::new(), true, false),
                    Some(date) => (
                        date.day().to_string(),
                        !picker.range.contains(date),
                        date == picker.value,
                    ),
                };
            write_button_label(&labels, &mut adds, &mut texts, entity, &label);
            if let Ok(mut day_node) = nodes.get_mut(entity) {
                sync_day_cell_node_layout(&mut day_node, empty);
            }
            if empty {
                // Out-of-month slot: keep the 42-cell grid position but render
                // nothing and accept no interaction. Transparent styles ensure
                // the state-style resolver cannot reapply the normal disabled
                // button palette; direct NONE colors cover the first frame
                // before the resolver converges.
                if let Ok(mut ec) = commands.get_entity(entity) {
                    ec.try_insert((DisabledButton, UiDisabled));
                    ec.try_insert(Pickable::IGNORE);
                    ec.try_insert(empty_day_visual_styles());
                    ec.try_insert(BackgroundColor(Color::NONE));
                    ec.try_insert(BorderColor::all(Color::NONE));
                }
            } else if let Ok(mut ec) = commands.get_entity(entity) {
                // Real day: restore normal button frame/picking; disabled
                // tracks the date range (both marker and visual state).
                if want_disabled {
                    ec.try_insert((DisabledButton, UiDisabled));
                } else {
                    ec.try_remove::<DisabledButton>();
                    ec.try_remove::<UiDisabled>();
                }
                ec.try_remove::<Pickable>();
                if let Some(normal) = default_day_visual_styles() {
                    ec.try_insert(normal);
                } else {
                    ec.try_remove::<UiStateVisualStyles>();
                }
            }
            let want_active = selected && !want_disabled;
            if active.get(entity).unwrap_or(false) != want_active {
                sync_button_active_state(&mut commands, entity, want_active);
            }
        }
        for (entity, marker) in &navs {
            if marker.picker != root {
                continue;
            }
            let can_move = if marker.delta < 0 {
                picker.visible_month.previous().is_some()
            } else {
                picker.visible_month.next().is_some()
            };
            if let Ok(mut ec) = commands.get_entity(entity) {
                if can_move {
                    ec.try_remove::<DisabledButton>();
                    ec.try_remove::<UiDisabled>();
                } else {
                    ec.try_insert((DisabledButton, UiDisabled));
                }
            }
        }
    }
}

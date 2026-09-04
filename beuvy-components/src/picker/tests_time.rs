//! Time picker headless tests plus plugin guards.
use super::tests::{click_button, flush, test_app, trigger_label};
use super::{
    AddTimePicker, DatePickerPlugin, PickerPlugin, TimePicker, TimePickerPlugin,
    TimePickerStepButton, can_step,
};
use crate::{TimeRange, TimeStep, TimeValue};
use beuvy_runtime::button::ButtonPlugin;
use beuvy_runtime::button::DisabledButton;
use beuvy_runtime::popup::PopupPlugin;
use bevy::ecs::message::Messages;
use bevy::prelude::*;

#[test]
fn plugin_registers_popup_and_button_guards() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_plugins(PickerPlugin);
    assert!(app.is_plugin_added::<PopupPlugin>());
    assert!(app.is_plugin_added::<ButtonPlugin>());
    app.update();
    let mut app2 = App::new();
    app2.add_plugins(MinimalPlugins)
        .add_plugins(DatePickerPlugin)
        .add_plugins(TimePickerPlugin);
    assert!(app2.is_plugin_added::<PopupPlugin>());
    app2.update();
}

#[test]
fn time_step_range_boundaries_use_time_range_api() {
    use super::time_picker::TimePickerValueChangedMessage;
    let mut app = test_app();
    let range = TimeRange::new(
        Some(TimeValue::from_iso("09:00").unwrap()),
        Some(TimeValue::from_iso("10:00").unwrap()),
    )
    .unwrap();
    let step = TimeStep::new(3_600_000).unwrap();
    assert!(!can_step(
        TimeValue::from_iso("09:00").unwrap(),
        range,
        step,
        -1
    ));
    assert!(can_step(
        TimeValue::from_iso("09:00").unwrap(),
        range,
        step,
        1
    ));
    let root = app
        .world_mut()
        .spawn(
            AddTimePicker::new("t", "09:00")
                .with_range(range)
                .with_step(step),
        )
        .id();
    flush(&mut app);
    let picker = app.world().get::<TimePicker>(root).expect("picker").clone();
    assert_eq!(picker.value.to_iso(), "09:00");
    let mut step_query = app.world_mut().query::<(Entity, &TimePickerStepButton)>();
    let prev = step_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.delta == -1)
        .map(|(entity, _)| entity)
        .expect("prev");
    let next = step_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.delta == 1)
        .map(|(entity, _)| entity)
        .expect("next");
    assert!(app.world().get::<DisabledButton>(prev).is_some());
    assert!(app.world().get::<DisabledButton>(next).is_none());
    app.world_mut()
        .resource_mut::<Messages<TimePickerValueChangedMessage>>()
        .clear();
    click_button(&mut app, next);
    app.update();
    let updated = app.world().get::<TimePicker>(root).expect("picker").clone();
    assert_eq!(updated.value.to_iso(), "10:00");
    let messages: Vec<_> = app
        .world()
        .resource::<Messages<TimePickerValueChangedMessage>>()
        .iter_current_update_messages()
        .cloned()
        .collect();
    assert!(
        messages
            .iter()
            .any(|message| message.entity == root && message.value.to_iso() == "10:00")
    );
    flush(&mut app);
    assert!(
        app.world().get::<DisabledButton>(next).is_some(),
        "max boundary disables next"
    );
    click_button(&mut app, next);
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<TimePicker>(root)
            .expect("picker")
            .value
            .to_iso(),
        "10:00"
    );
    let bad = app
        .world_mut()
        .spawn(AddTimePicker::new("bad", "bogus").with_range(range))
        .id();
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<TimePicker>(bad)
            .expect("picker")
            .value
            .to_iso(),
        "09:00"
    );
}

#[test]
fn time_open_close_and_trigger_label_follow_step() {
    let mut app = test_app();
    let root = app
        .world_mut()
        .spawn(AddTimePicker::new("ot", "09:00"))
        .id();
    flush(&mut app);
    let picker = app.world().get::<TimePicker>(root).expect("picker").clone();
    click_button(&mut app, picker.trigger);
    flush(&mut app);
    assert!(app.world().get::<TimePicker>(root).expect("picker").open);
    let next = app
        .world_mut()
        .query::<(Entity, &TimePickerStepButton)>()
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.delta == 1)
        .map(|(entity, _)| entity)
        .expect("next");
    click_button(&mut app, next);
    app.update();
    assert_eq!(
        app.world()
            .get::<TimePicker>(root)
            .expect("picker")
            .value
            .to_iso(),
        "09:01"
    );
    flush(&mut app);
    assert_eq!(trigger_label(&app, picker.trigger), "09:01");
}

mod common;

use beuvy_automation::{UiEffect, UiHandle, UiSelector};
use beuvy_runtime::button::{ButtonClickMessage, DisabledButton};
use beuvy_runtime::input::{InputField, InputSubmitMessage, InputType, InputValueChangedMessage};
use beuvy_runtime::link::LinkActivatedMessage;
use beuvy_runtime::select::{Select, SelectValueChangedMessage};
use bevy::prelude::*;
use bevy::ui::ScrollPosition;
use common::{spawn_button, spawn_input, spawn_link, spawn_select, spawn_test_id_button, test_app};

#[test]
fn activate_button_emits_click_and_journals() {
    let mut app = test_app();
    let entity = spawn_button(&mut app, "save", "save");
    app.update();

    let handle = UiHandle::from_ref_id("save");
    assert!(handle.is_present(app.world()));
    handle.activate(app.world_mut());
    app.update();

    assert!(
        app.world()
            .resource::<Messages<ButtonClickMessage>>()
            .iter_current_update_messages()
            .any(|message| message.entity == entity)
    );
    let snapshot = handle.snapshot(app.world_mut()).expect("snapshot");
    assert_eq!(snapshot.role.as_deref(), Some("button"));
    assert!(snapshot.emitted_actions.contains(&UiEffect::Activated));
}

#[test]
fn activate_link_emits_activation() {
    let mut app = test_app();
    spawn_link(&mut app, "docs", "docs", "https://example.com");
    app.update();

    UiHandle::from_ref_id("docs").activate(app.world_mut());
    app.update();

    assert!(
        app.world()
            .resource::<Messages<LinkActivatedMessage>>()
            .iter_current_update_messages()
            .any(|message| message.href == "https://example.com")
    );
}

#[test]
fn activate_by_test_id_reaches_untagged_button() {
    let mut app = test_app();
    let entity = spawn_test_id_button(&mut app, "save-btn", "save");
    app.update();

    let handle = UiHandle::from_test_id("save-btn");
    handle.activate(app.world_mut());
    app.update();

    assert!(
        app.world()
            .resource::<Messages<ButtonClickMessage>>()
            .iter_current_update_messages()
            .any(|message| message.entity == entity)
    );
}

#[test]
fn activate_select_toggles_open_and_panel_display() {
    let mut app = test_app();
    let fixture = spawn_select(
        &mut app,
        "trip",
        "trip",
        "en",
        &[("en", false), ("zh", false)],
    );
    app.update();

    let handle = UiHandle::from_ref_id("trip");
    handle.activate(app.world_mut());
    app.update();
    assert!(
        app.world()
            .get::<Select>(fixture.root)
            .expect("select")
            .open
    );
    assert_eq!(
        app.world()
            .get::<Node>(fixture.panel)
            .expect("panel")
            .display,
        Display::Flex
    );

    handle.activate(app.world_mut());
    app.update();
    assert!(
        !app.world()
            .get::<Select>(fixture.root)
            .expect("select")
            .open
    );
    let snapshot = handle.snapshot(app.world_mut()).expect("snapshot");
    assert_eq!(snapshot.open, Some(false));
    assert!(snapshot.emitted_actions.contains(&UiEffect::Closed));
}

#[test]
fn select_value_updates_and_closes_panel() {
    let mut app = test_app();
    let fixture = spawn_select(
        &mut app,
        "trip",
        "trip",
        "en",
        &[("en", false), ("zh", false), ("fr", true)],
    );
    app.update();

    let handle = UiHandle::from_ref_id("trip");
    handle.open(app.world_mut());
    app.update();
    handle.select(app.world_mut(), "zh");
    app.update();

    let select = app.world().get::<Select>(fixture.root).expect("select");
    assert_eq!(select.value, "zh");
    assert!(!select.open);
    assert!(
        app.world()
            .resource::<Messages<SelectValueChangedMessage>>()
            .iter_current_update_messages()
            .any(|message| message.entity == fixture.root && message.value == "zh")
    );

    handle.select(app.world_mut(), "fr");
    app.update();
    assert_eq!(
        app.world()
            .get::<Select>(fixture.root)
            .expect("select")
            .value,
        "zh"
    );
    let snapshot = handle.snapshot(app.world_mut()).expect("snapshot");
    assert!(snapshot.emitted_actions.contains(&UiEffect::Disabled));
}

#[test]
fn disabled_target_does_not_emit() {
    let mut app = test_app();
    let entity = spawn_button(&mut app, "save", "save");
    app.world_mut().entity_mut(entity).insert(DisabledButton);
    app.update();

    let handle = UiHandle::from_ref_id("save");
    handle.activate(app.world_mut());
    app.update();

    assert!(
        app.world()
            .resource::<Messages<ButtonClickMessage>>()
            .is_empty()
    );
    let snapshot = handle.snapshot(app.world_mut()).expect("snapshot");
    assert!(!snapshot.enabled);
    assert!(snapshot.emitted_actions.contains(&UiEffect::Disabled));
}

#[test]
fn set_value_replaces_and_type_text_appends() {
    let mut app = test_app();
    let entity = spawn_input(&mut app, "email", "email", InputType::Text, "old");
    app.update();

    let handle = UiHandle::from_ref_id("email");
    handle.set_value(app.world_mut(), "new");
    app.update();
    assert_eq!(
        app.world()
            .get::<InputField>(entity)
            .expect("input")
            .value(),
        "new"
    );

    handle.type_text(app.world_mut(), "!");
    app.update();
    assert_eq!(
        app.world()
            .get::<InputField>(entity)
            .expect("input")
            .value(),
        "new!"
    );
    assert!(
        app.world()
            .resource::<Messages<InputValueChangedMessage>>()
            .iter_current_update_messages()
            .any(|message| message.entity == entity && message.value == "new!")
    );
}

#[test]
fn set_value_toggles_checkbox() {
    let mut app = test_app();
    let entity = spawn_input(&mut app, "agree", "agree", InputType::Checkbox, "");
    app.update();

    UiHandle::from_ref_id("agree").set_value(app.world_mut(), "true");
    app.update();
    assert!(
        app.world()
            .get::<InputField>(entity)
            .expect("input")
            .checked
    );
}

#[test]
fn submit_emits_submit_message() {
    let mut app = test_app();
    let entity = spawn_input(&mut app, "email", "email", InputType::Text, "a@b.c");
    app.update();

    UiHandle::from_ref_id("email").submit(app.world_mut());
    app.update();

    assert!(
        app.world()
            .resource::<Messages<InputSubmitMessage>>()
            .iter_current_update_messages()
            .any(|message| message.entity == entity && message.name == "email")
    );
}

#[test]
fn scroll_updates_position() {
    let mut app = test_app();
    let scroller = app
        .world_mut()
        .spawn((
            Node::default(),
            ScrollPosition::default(),
            beuvy_declarative::DeclarativeResolvedRef("list".to_string()),
        ))
        .id();
    app.update();

    UiHandle::from_ref_id("list").scroll(app.world_mut(), 0.0, 40.0);
    app.update();

    assert_eq!(
        app.world()
            .get::<ScrollPosition>(scroller)
            .expect("scroller")
            .0
            .y,
        40.0
    );
}

#[test]
fn unresolved_selector_journals_unresolved() {
    let mut app = test_app();
    app.update();

    let handle = UiHandle::new(UiSelector::test_id("missing"));
    handle.activate(app.world_mut());
    app.update();

    assert!(
        app.world()
            .resource::<beuvy_automation::UiActionJournal>()
            .records()
            .iter()
            .any(|record| record.effect == UiEffect::Unresolved)
    );
}

mod common;

use beuvy_automation::{UiHandle, UiRefRegistry, UiSelector};
use beuvy_declarative::{DeclarativeNodeId, DeclarativeRefRects, UiValue};
use bevy::prelude::*;
use common::{spawn_button, spawn_select, spawn_test_id_button, test_app};

#[test]
fn registry_indexes_ref_test_id_role_and_name() {
    let mut app = test_app();
    spawn_button(&mut app, "save", "save-name");
    spawn_test_id_button(&mut app, "float", "float-name");
    app.update();

    let registry = app.world().resource::<UiRefRegistry>();
    let by_ref = registry
        .find(&UiSelector::ref_id("save"))
        .expect("ref entry");
    assert_eq!(by_ref.role.as_deref(), Some("button"));
    assert_eq!(by_ref.name.as_deref(), Some("save-name"));

    let by_test_id = registry
        .find(&UiSelector::test_id("float"))
        .expect("test-id entry");
    assert_eq!(by_test_id.ref_id, None);
    assert_eq!(by_test_id.name.as_deref(), Some("float-name"));
}

#[test]
fn selector_requires_every_populated_field() {
    let mut app = test_app();
    spawn_button(&mut app, "save", "save-name");
    app.update();

    let registry = app.world().resource::<UiRefRegistry>();
    let mismatched = UiSelector {
        ref_id: Some("save".to_string()),
        role: Some("link".to_string()),
        ..UiSelector::default()
    };
    assert!(registry.find(&mismatched).is_none());
    assert!(registry.find(&UiSelector::default()).is_none());
}

#[test]
fn registry_tracks_declarative_node_id() {
    let mut app = test_app();
    app.world_mut().spawn((
        beuvy_runtime::button::Button {
            name: "node".to_string(),
            button_type: beuvy_runtime::button::ButtonType::Button,
        },
        beuvy_declarative::DeclarativeResolvedRef("node-ref".to_string()),
        DeclarativeNodeId("0/1/2".to_string()),
    ));
    app.update();

    let registry = app.world().resource::<UiRefRegistry>();
    let entry = registry
        .find(&UiSelector::ref_id("node-ref"))
        .expect("ref entry");
    assert_eq!(entry.node_id.as_deref(), Some("0/1/2"));
}

#[test]
fn snapshot_reads_ref_rect_bounds() {
    let mut app = test_app();
    app.init_resource::<DeclarativeRefRects>();
    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "save",
            UiValue::object([
                ("x", UiValue::from(10.0)),
                ("y", UiValue::from(20.0)),
                ("width", UiValue::from(120.0)),
                ("height", UiValue::from(32.0)),
            ]),
        );
    spawn_button(&mut app, "save", "save");
    app.update();

    let snapshot = UiHandle::from_ref_id("save")
        .snapshot(app.world_mut())
        .expect("snapshot");
    let bounds = snapshot.bounds.expect("bounds");
    assert_eq!(bounds.x, 10.0);
    assert_eq!(bounds.y, 20.0);
    assert_eq!(bounds.width, 120.0);
    assert_eq!(bounds.height, 32.0);
}

#[test]
fn snapshot_reports_hidden_nodes() {
    let mut app = test_app();
    let entity = spawn_button(&mut app, "save", "save");
    app.world_mut().entity_mut(entity).insert(Node {
        display: Display::None,
        ..default()
    });
    app.update();

    let snapshot = UiHandle::from_ref_id("save")
        .snapshot(app.world_mut())
        .expect("snapshot");
    assert!(!snapshot.visible);
}

#[test]
fn snapshot_without_layout_or_rect_has_no_bounds() {
    let mut app = test_app();
    spawn_button(&mut app, "save", "save");
    app.update();

    let snapshot = UiHandle::from_ref_id("save")
        .snapshot(app.world_mut())
        .expect("snapshot");
    assert!(snapshot.bounds.is_none());
}

#[test]
fn snapshot_reports_select_value_and_open_state() {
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
    handle.open(app.world_mut());
    app.update();

    let snapshot = handle.snapshot(app.world_mut()).expect("snapshot");
    assert_eq!(snapshot.role.as_deref(), Some("select"));
    assert_eq!(snapshot.open, Some(true));
    assert_eq!(snapshot.value.as_deref(), Some("en"));
    assert!(snapshot.enabled);
    assert_eq!(
        app.world()
            .get::<Node>(fixture.panel)
            .expect("panel")
            .display,
        Display::Flex
    );
}

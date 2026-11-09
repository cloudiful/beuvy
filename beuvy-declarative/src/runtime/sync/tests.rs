use super::*;
use crate::DeclarativeEventKind;
use crate::ast::{
    DeclarativeBinaryOp, DeclarativeClassBinding, DeclarativeConditionExpr, DeclarativeConditional,
    DeclarativeForEach, DeclarativeNodeStyleBinding, DeclarativeNumber, DeclarativeRefSource,
    DeclarativeRuntimeExpr, DeclarativeRuntimeStmt, DeclarativeSelectOption,
    DeclarativeUiTextContent, DeclarativeUiTextSegment,
};
use crate::runtime::state::{
    DeclarativeActionMessage, DeclarativeBindingDeps, DeclarativeBindingKind,
    DeclarativeClassBindings, DeclarativeDependencyIndex, DeclarativeDirtyBindings,
    DeclarativeEventBindings, DeclarativeEventData, DeclarativeFieldsetState,
    DeclarativeFormResetMessage, DeclarativeFormSubmitMessage, DeclarativeLocalState,
    DeclarativeModelBinding, DeclarativeNodeId, DeclarativeNodeStyleBindingComponent,
    DeclarativeRefBinding, DeclarativeRefRects, DeclarativeResolvedRef,
    DeclarativeRootComputedLocals, DeclarativeRootViewModel, DeclarativeSelectTextBindings,
    DeclarativeShowExpr, DeclarativeTextBinding, DeclarativeUiRuntimeValues,
    DeclarativeValueBinding, ResolvedDeclarativeEventBinding,
};
use crate::value::UiValue;
use beuvy_runtime::SelectValueChangedMessage;
use beuvy_runtime::button::ButtonClickMessage;
use beuvy_runtime::button::ButtonLabel;
use beuvy_runtime::input::{
    InputField, InputRuntimeValue, InputType, InputValueChangedMessage, TextEditState, UndoStack,
};
use beuvy_runtime::link::LinkActivatedMessage;
use beuvy_runtime::select::SelectOptionState;
use beuvy_runtime::text::FontResource;
use beuvy_runtime::{Select, SelectPanel};
use bevy::camera::NormalizedRenderTarget;
use bevy::ecs::message::Messages;
use bevy::ecs::system::SystemState;
use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::backend::HitData;
use bevy::picking::events::Pointer;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashMap};

fn init_dirty_resources(app: &mut App) {
    app.init_resource::<DeclarativeDependencyIndex>()
        .init_resource::<DeclarativeDirtyBindings>();
}

fn mark_dirty(app: &mut App, kind: DeclarativeBindingKind, entity: Entity) {
    app.world_mut()
        .resource_mut::<DeclarativeDirtyBindings>()
        .mark(kind, entity);
}

fn test_input_field(input_type: InputType, value: &str) -> InputField {
    InputField {
        name: "volume".to_string(),
        input_type,
        checked: false,
        placeholder: String::new(),
        viewport_entity: None,
        text_entity: Some(Entity::PLACEHOLDER),
        selection_entity: Some(Entity::PLACEHOLDER),
        caret_entity: Some(Entity::PLACEHOLDER),
        edit_state: TextEditState::with_text(value),
        initial_value: value.to_string(),
        initial_checked: false,
        min: None,
        max: None,
        step: None,
        caret_blink_resume_at: 0.0,
        preferred_caret_x: None,
        undo_stack: UndoStack::default(),
    }
}

fn test_event_binding(kind: DeclarativeEventKind) -> DeclarativeEventBindings {
    DeclarativeEventBindings(vec![ResolvedDeclarativeEventBinding {
        kind,
        action_id: format!("action.{kind:?}").to_lowercase(),
        params: BTreeMap::from([("key".to_string(), "value".to_string())]),
    }])
}

fn action_messages(world: &mut World) -> Vec<DeclarativeActionMessage> {
    world.flush();
    world
        .resource::<Messages<DeclarativeActionMessage>>()
        .iter_current_update_messages()
        .cloned()
        .collect()
}

#[test]
fn numeric_field_value_sync_accepts_text_value() {
    let mut app = App::new();
    app.insert_resource(DeclarativeUiRuntimeValues::default())
        .init_resource::<DeclarativeRefRects>()
        .insert_resource(FontResource::default())
        .add_systems(Update, sync_declarative_field_values);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            test_input_field(InputType::Range, "0"),
            DeclarativeValueBinding("settings.volume".to_string()),
            DeclarativeRootViewModel(UiValue::object([(
                "settings",
                UiValue::object([("volume", UiValue::from("75"))]),
            )])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::FieldValue, entity);

    app.update();

    assert_eq!(
        app.world()
            .entity(entity)
            .get::<InputField>()
            .map(|field| field.value()),
        Some("75")
    );
}

#[test]
fn value_binding_does_not_write_input_change_to_runtime_store() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .add_message::<InputValueChangedMessage>()
        .add_systems(Update, write_input_values_to_runtime_store);

    let entity = app
        .world_mut()
        .spawn((
            test_input_field(InputType::Range, "10"),
            DeclarativeValueBinding("settings.volume".to_string()),
        ))
        .id();

    app.world_mut().write_message(InputValueChangedMessage {
        entity,
        name: "volume".to_string(),
        value: "42".to_string(),
        runtime_value: InputRuntimeValue::Number(42.0),
    });
    app.update();

    assert!(
        app.world()
            .resource::<DeclarativeUiRuntimeValues>()
            .get("settings.volume")
            .is_none()
    );
}

#[test]
fn button_click_dispatches_activate_action_message() {
    let mut app = App::new();
    app.add_message::<ButtonClickMessage>()
        .add_message::<DeclarativeActionMessage>()
        .add_systems(Update, dispatch_activate_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("button_node".to_string()),
            test_event_binding(DeclarativeEventKind::Activate),
        ))
        .id();

    app.world_mut().write_message(ButtonClickMessage {
        button: Default::default(),
        entity,
    });
    app.update();

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].entity, entity);
    assert_eq!(actions[0].node_id, "button_node");
    assert_eq!(actions[0].kind, DeclarativeEventKind::Activate);
    assert_eq!(actions[0].event_data, DeclarativeEventData::Activate);
}

#[test]
fn link_activate_dispatches_activate_action_message() {
    let mut app = App::new();
    app.add_message::<LinkActivatedMessage>()
        .add_message::<DeclarativeActionMessage>()
        .add_systems(Update, dispatch_activate_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("link_node".to_string()),
            test_event_binding(DeclarativeEventKind::Activate),
        ))
        .id();

    app.world_mut().write_message(LinkActivatedMessage {
        entity,
        name: "docs".to_string(),
        href: "/docs".to_string(),
    });
    app.update();

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].event_data, DeclarativeEventData::Activate);
}

#[test]
fn v_model_writes_input_change_to_runtime_store() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .add_message::<InputValueChangedMessage>()
        .add_systems(Update, write_input_values_to_runtime_store);

    let entity = app
        .world_mut()
        .spawn((
            test_input_field(InputType::Range, "10"),
            DeclarativeValueBinding("settings.volume".to_string()),
            DeclarativeModelBinding,
        ))
        .id();

    app.world_mut().write_message(InputValueChangedMessage {
        entity,
        name: "volume".to_string(),
        value: "42".to_string(),
        runtime_value: InputRuntimeValue::Number(42.0),
    });
    app.update();

    assert_eq!(
        app.world()
            .resource::<DeclarativeUiRuntimeValues>()
            .get("settings.volume"),
        Some(&UiValue::from(42.0_f64))
    );
}

#[test]
fn checkbox_v_model_writes_bool_to_runtime_store() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .add_message::<InputValueChangedMessage>()
        .add_systems(Update, write_input_values_to_runtime_store);

    let entity = app
        .world_mut()
        .spawn((
            InputField {
                name: "enabled".to_string(),
                input_type: InputType::Checkbox,
                checked: true,
                placeholder: String::new(),
                viewport_entity: None,
                text_entity: None,
                selection_entity: None,
                caret_entity: None,
                edit_state: TextEditState::with_text(""),
                initial_value: String::new(),
                initial_checked: true,
                min: None,
                max: None,
                step: None,
                caret_blink_resume_at: 0.0,
                preferred_caret_x: None,
                undo_stack: Default::default(),
            },
            DeclarativeValueBinding("settings.enabled".to_string()),
            DeclarativeModelBinding,
        ))
        .id();

    app.world_mut().write_message(InputValueChangedMessage {
        entity,
        name: "enabled".to_string(),
        value: "true".to_string(),
        runtime_value: InputRuntimeValue::Bool(true),
    });
    app.update();

    assert_eq!(
        app.world()
            .resource::<DeclarativeUiRuntimeValues>()
            .get("settings.enabled"),
        Some(&UiValue::Bool(true))
    );
}

#[test]
fn input_change_dispatches_input_and_change_action_messages() {
    let mut app = App::new();
    app.add_message::<InputValueChangedMessage>()
        .add_message::<DeclarativeActionMessage>()
        .add_systems(Update, dispatch_input_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("input_node".to_string()),
            DeclarativeEventBindings(vec![
                ResolvedDeclarativeEventBinding {
                    kind: DeclarativeEventKind::Input,
                    action_id: "action.input".to_string(),
                    params: BTreeMap::new(),
                },
                ResolvedDeclarativeEventBinding {
                    kind: DeclarativeEventKind::Change,
                    action_id: "action.change".to_string(),
                    params: BTreeMap::new(),
                },
            ]),
        ))
        .id();

    app.world_mut().write_message(InputValueChangedMessage {
        entity,
        name: "title".to_string(),
        value: "next".to_string(),
        runtime_value: InputRuntimeValue::Text("next".to_string()),
    });
    app.update();

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 2);
    assert!(actions.iter().any(|action| matches!(
        &action.event_data,
        DeclarativeEventData::Input { value, runtime_value }
            if value == "next" && runtime_value == &InputRuntimeValue::Text("next".to_string())
    )));
    assert!(actions.iter().any(|action| matches!(
        &action.event_data,
        DeclarativeEventData::Change { value } if value == "next"
    )));
}

#[test]
fn select_change_dispatches_change_action_message() {
    let mut app = App::new();
    app.add_message::<SelectValueChangedMessage>()
        .add_message::<DeclarativeActionMessage>()
        .add_systems(Update, dispatch_select_change_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("select_node".to_string()),
            test_event_binding(DeclarativeEventKind::Change),
        ))
        .id();

    app.world_mut().write_message(SelectValueChangedMessage {
        entity,
        name: "theme".to_string(),
        value: "dark".to_string(),
    });
    app.update();

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 1);
    assert!(matches!(
        &actions[0].event_data,
        DeclarativeEventData::Change { value } if value == "dark"
    ));
}

#[test]
fn scroll_position_change_dispatches_scroll_action_message() {
    let mut app = App::new();
    app.add_message::<DeclarativeActionMessage>()
        .add_systems(Update, dispatch_scroll_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("scroll_node".to_string()),
            test_event_binding(DeclarativeEventKind::Scroll),
            ScrollPosition(Vec2::ZERO),
        ))
        .id();

    app.world_mut()
        .entity_mut(entity)
        .insert(ScrollPosition(Vec2::new(12.0, 34.0)));
    app.update();

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 1);
    assert!(matches!(
        &actions[0].event_data,
        DeclarativeEventData::Scroll { scroll_x, scroll_y }
            if *scroll_x == 12.0 && *scroll_y == 34.0
    ));
}

#[test]
fn wheel_pointer_event_dispatches_wheel_action_message() {
    let mut app = App::new();
    app.add_message::<DeclarativeActionMessage>()
        .add_observer(dispatch_wheel_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("wheel_node".to_string()),
            test_event_binding(DeclarativeEventKind::Wheel),
        ))
        .id();
    app.world_mut().flush();

    let event = PointerScroll {
        entity,
        pointer: Pointer::new(
            bevy::picking::pointer::PointerId::Mouse,
            bevy::picking::pointer::Location {
                target: NormalizedRenderTarget::None {
                    width: 1280,
                    height: 720,
                },
                position: Vec2::new(20.0, 40.0),
            },
        ),
        unit: MouseScrollUnit::Line,
        x: 1.0,
        y: -2.0,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        phase: bevy::input::touch::TouchPhase::Moved,
    };
    app.world_mut().trigger(event);

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 1);
    assert!(matches!(
        &actions[0].event_data,
        DeclarativeEventData::Wheel { delta_x, delta_y, unit }
            if *delta_x == 1.0 && *delta_y == -2.0 && *unit == MouseScrollUnit::Line
    ));
}

#[test]
fn form_submit_and_reset_dispatch_action_messages() {
    let mut app = App::new();
    app.add_message::<DeclarativeFormSubmitMessage>()
        .add_message::<DeclarativeFormResetMessage>()
        .add_message::<DeclarativeActionMessage>()
        .add_systems(Update, dispatch_submit_reset_actions);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeNodeId("form_node".to_string()),
            DeclarativeEventBindings(vec![
                ResolvedDeclarativeEventBinding {
                    kind: DeclarativeEventKind::Submit,
                    action_id: "action.submit".to_string(),
                    params: BTreeMap::new(),
                },
                ResolvedDeclarativeEventBinding {
                    kind: DeclarativeEventKind::Reset,
                    action_id: "action.reset".to_string(),
                    params: BTreeMap::new(),
                },
            ]),
        ))
        .id();

    app.world_mut().write_message(DeclarativeFormSubmitMessage {
        entity,
        values: HashMap::from([("name".to_string(), UiValue::from("pilot"))]),
    });
    app.world_mut()
        .write_message(DeclarativeFormResetMessage { entity });
    app.update();

    let actions = action_messages(app.world_mut());
    assert_eq!(actions.len(), 2);
    assert!(actions.iter().any(|action| matches!(
        &action.event_data,
        DeclarativeEventData::Submit { values } if values.get("name") == Some(&UiValue::from("pilot"))
    )));
    assert!(
        actions
            .iter()
            .any(|action| action.event_data == DeclarativeEventData::Reset)
    );
}

#[test]
fn radio_field_value_sync_marks_selected_option() {
    let mut app = App::new();
    app.insert_resource(DeclarativeUiRuntimeValues::default())
        .init_resource::<DeclarativeRefRects>()
        .insert_resource(FontResource::default())
        .add_systems(Update, sync_declarative_field_values);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            InputField {
                name: "mode".to_string(),
                input_type: InputType::Radio,
                checked: false,
                placeholder: String::new(),
                viewport_entity: None,
                text_entity: None,
                selection_entity: None,
                caret_entity: None,
                edit_state: TextEditState::with_text("easy"),
                initial_value: "easy".to_string(),
                initial_checked: false,
                min: None,
                max: None,
                step: None,
                caret_blink_resume_at: 0.0,
                preferred_caret_x: None,
                undo_stack: Default::default(),
            },
            DeclarativeValueBinding("settings.mode".to_string()),
            DeclarativeModelBinding,
            DeclarativeRootViewModel(UiValue::object([(
                "settings",
                UiValue::object([("mode", UiValue::from("easy"))]),
            )])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::FieldValue, entity);

    app.update();

    assert_eq!(
        app.world()
            .get::<InputField>(entity)
            .map(|field| field.checked),
        Some(true)
    );
}

#[test]
fn v_show_updates_visibility_without_rebuild() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_visibility);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Visibility::Visible,
            DeclarativeShowExpr(DeclarativeConditionExpr::Binding(
                "settings.visible".to_string(),
            )),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set("settings.visible", false);
    mark_dirty(&mut app, DeclarativeBindingKind::Visibility, entity);
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(entity),
        Some(&Visibility::Hidden)
    );

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set("settings.visible", true);
    mark_dirty(&mut app, DeclarativeBindingKind::Visibility, entity);
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(entity),
        Some(&Visibility::Inherited)
    );
}

#[test]
fn dirty_index_ignores_unrelated_runtime_keys() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .init_resource::<DeclarativeDependencyIndex>()
        .init_resource::<DeclarativeDirtyBindings>()
        .add_systems(Update, index_text_binding_dependencies)
        .add_systems(
            Update,
            collect_declarative_dirty_bindings.after(index_text_binding_dependencies),
        );

    let entity = app
        .world_mut()
        .spawn(DeclarativeTextBinding(DeclarativeUiTextContent::Bind {
            path: "info.title".to_string(),
        }))
        .id();

    app.update();
    app.world_mut()
        .resource_mut::<DeclarativeDirtyBindings>()
        .clear();
    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .clear_changed_paths();

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set("other.path", "x");
    app.update();

    assert_eq!(
        app.world()
            .resource::<DeclarativeDirtyBindings>()
            .entities(DeclarativeBindingKind::Text)
            .collect::<Vec<_>>(),
        Vec::<Entity>::new()
    );
    assert!(
        app.world()
            .entity(entity)
            .contains::<DeclarativeBindingDeps>()
    );
}

#[test]
fn dirty_index_scopes_local_state_to_owner() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .init_resource::<DeclarativeDependencyIndex>()
        .init_resource::<DeclarativeDirtyBindings>()
        .add_systems(Update, index_text_binding_dependencies)
        .add_systems(
            Update,
            collect_declarative_dirty_bindings.after(index_text_binding_dependencies),
        );

    let owner_a = app
        .world_mut()
        .spawn(DeclarativeLocalState(HashMap::from([(
            "label".to_string(),
            UiValue::from("A"),
        )])))
        .id();
    let owner_b = app
        .world_mut()
        .spawn(DeclarativeLocalState(HashMap::from([(
            "label".to_string(),
            UiValue::from("B"),
        )])))
        .id();
    let entity_a = app
        .world_mut()
        .spawn((
            ChildOf(owner_a),
            DeclarativeTextBinding(DeclarativeUiTextContent::Bind {
                path: "label".to_string(),
            }),
        ))
        .id();
    let entity_b = app
        .world_mut()
        .spawn((
            ChildOf(owner_b),
            DeclarativeTextBinding(DeclarativeUiTextContent::Bind {
                path: "label".to_string(),
            }),
        ))
        .id();
    app.update();
    app.world_mut()
        .resource_mut::<DeclarativeDirtyBindings>()
        .clear();
    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .clear_changed_paths();

    app.world_mut()
        .entity_mut(owner_a)
        .get_mut::<DeclarativeLocalState>()
        .expect("owner a local state")
        .0
        .insert("label".to_string(), UiValue::from("A2"));
    app.update();

    let dirty_entities = app
        .world()
        .resource::<DeclarativeDirtyBindings>()
        .entities(DeclarativeBindingKind::Text)
        .collect::<Vec<_>>();
    assert_eq!(dirty_entities, vec![entity_a]);
    assert_ne!(entity_b, entity_a);
}

#[test]
fn text_binding_updates_from_runtime_store_without_rebuild() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_text_bindings);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Text::new("old"),
            DeclarativeTextBinding(DeclarativeUiTextContent::Bind {
                path: "info_panel.title".to_string(),
            }),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set("info_panel.title", "New Title");
    mark_dirty(&mut app, DeclarativeBindingKind::Text, entity);
    app.update();

    assert_eq!(
        app.world()
            .entity(entity)
            .get::<Text>()
            .map(|text| text.0.as_str()),
        Some("New Title")
    );
}

#[test]
fn button_label_mixed_content_updates_from_runtime_store() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_button_text_bindings);
    init_dirty_resources(&mut app);

    let label = app.world_mut().spawn(Text::new("old")).id();
    let button = app
        .world_mut()
        .spawn((
            ButtonLabel { entity: label },
            DeclarativeTextBinding(DeclarativeUiTextContent::Segments {
                segments: vec![
                    DeclarativeUiTextSegment::Static {
                        text: "Open ".to_string(),
                    },
                    DeclarativeUiTextSegment::Bind {
                        path: "count".to_string(),
                    },
                ],
            }),
        ))
        .id();
    app.world_mut()
        .entity_mut(button)
        .insert(DeclarativeBindingDeps::default());

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set("count", 7);
    mark_dirty(&mut app, DeclarativeBindingKind::Text, button);
    app.update();

    assert_eq!(
        app.world()
            .entity(label)
            .get::<Text>()
            .map(|text| text.0.as_str()),
        Some("Open 7")
    );
    assert!(app.world().entity(button).contains::<ButtonLabel>());
}

#[test]
fn select_option_and_trigger_labels_update_from_runtime_store() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_select_bindings);
    init_dirty_resources(&mut app);

    let trigger_label = app.world_mut().spawn(Text::new("Old")).id();
    let trigger = app
        .world_mut()
        .spawn(ButtonLabel {
            entity: trigger_label,
        })
        .id();
    let option_label = app.world_mut().spawn(Text::new("Old")).id();
    let option_button = app
        .world_mut()
        .spawn(ButtonLabel {
            entity: option_label,
        })
        .id();

    let option_source = DeclarativeSelectOption {
        value: None,
        value_binding: Some("entry.value".to_string()),
        content: DeclarativeUiTextContent::Bind {
            path: "entry.text".to_string(),
        },
        selected: false,
        disabled: false,
        disabled_expr: None,
        conditional: DeclarativeConditional::Always,
        repeat: Some(DeclarativeForEach {
            source: "options".to_string(),
            item_alias: "entry".to_string(),
            index_alias: None,
            key_expr: None,
        }),
    };

    let select_entity = app
        .world_mut()
        .spawn((
            DeclarativeSelectTextBindings(vec![option_source]),
            Select {
                name: "language".to_string(),
                value: "one".to_string(),
                initial_value: "one".to_string(),
                options: vec![SelectOptionState {
                    entity: option_button,
                    value: "one".to_string(),
                    text: "Old".to_string(),
                    localized_text: None,
                    localized_text_format: None,
                    disabled: false,
                }],
                panel: Entity::PLACEHOLDER,
                trigger,
                chevron_glyph: Entity::PLACEHOLDER,
                open: false,
                disabled: false,
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(select_entity)
        .insert(DeclarativeBindingDeps::default());

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set(
            "options",
            UiValue::list([UiValue::object([
                ("value", UiValue::from("one")),
                ("text", UiValue::from("Updated")),
            ])]),
        );
    mark_dirty(&mut app, DeclarativeBindingKind::Select, select_entity);
    app.update();

    assert_eq!(
        app.world()
            .entity(option_label)
            .get::<Text>()
            .map(|text| text.0.as_str()),
        Some("Updated")
    );
    assert_eq!(
        app.world()
            .entity(trigger_label)
            .get::<Text>()
            .map(|text| text.0.as_str()),
        Some("Updated")
    );
}

#[test]
fn fieldset_disabled_state_recovers_when_expression_turns_false() {
    let mut app = App::new();
    app.add_systems(
        Update,
        crate::runtime::semantic::sync_fieldset_disabled_states,
    );

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeRootViewModel(UiValue::object([(
                "settings",
                UiValue::object([("disabled", UiValue::from(false))]),
            )])),
            DeclarativeFieldsetState {
                explicit_disabled: false,
                disabled_expr: Some(DeclarativeConditionExpr::Binding(
                    "settings.disabled".to_string(),
                )),
                expr_disabled: false,
                resolved_disabled: false,
            },
        ))
        .id();

    app.update();
    assert_eq!(
        app.world()
            .get::<DeclarativeFieldsetState>(entity)
            .map(|state| state.resolved_disabled),
        Some(false)
    );

    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeRootViewModel(UiValue::object([(
            "settings",
            UiValue::object([("disabled", UiValue::from(true))]),
        )])));
    app.update();
    assert_eq!(
        app.world()
            .get::<DeclarativeFieldsetState>(entity)
            .map(|state| state.resolved_disabled),
        Some(true)
    );

    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeRootViewModel(UiValue::object([(
            "settings",
            UiValue::object([("disabled", UiValue::from(false))]),
        )])));
    app.update();
    assert_eq!(
        app.world()
            .get::<DeclarativeFieldsetState>(entity)
            .map(|state| state.resolved_disabled),
        Some(false)
    );
}

#[test]
fn select_binding_rebuilds_when_option_count_changes() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_select_bindings);
    init_dirty_resources(&mut app);

    let trigger_label = app.world_mut().spawn(Text::new("One")).id();
    let trigger = app
        .world_mut()
        .spawn(ButtonLabel {
            entity: trigger_label,
        })
        .id();
    let option_label = app.world_mut().spawn(Text::new("One")).id();
    let option_button = app
        .world_mut()
        .spawn(ButtonLabel {
            entity: option_label,
        })
        .id();

    let option_source = DeclarativeSelectOption {
        value: None,
        value_binding: Some("entry.value".to_string()),
        content: DeclarativeUiTextContent::Bind {
            path: "entry.text".to_string(),
        },
        selected: false,
        disabled: false,
        disabled_expr: None,
        conditional: DeclarativeConditional::Always,
        repeat: Some(DeclarativeForEach {
            source: "options".to_string(),
            item_alias: "entry".to_string(),
            index_alias: None,
            key_expr: None,
        }),
    };

    let panel = app.world_mut().spawn((SelectPanel, Node::default())).id();
    let select_entity = app
        .world_mut()
        .spawn((
            DeclarativeSelectTextBindings(vec![option_source]),
            DeclarativeBindingDeps::default(),
            Select {
                name: "language".to_string(),
                value: "one".to_string(),
                initial_value: "one".to_string(),
                options: vec![SelectOptionState {
                    entity: option_button,
                    value: "one".to_string(),
                    text: "One".to_string(),
                    localized_text: None,
                    localized_text_format: None,
                    disabled: false,
                }],
                panel,
                trigger,
                chevron_glyph: Entity::PLACEHOLDER,
                open: false,
                disabled: false,
            },
        ))
        .id();

    app.world_mut()
        .resource_mut::<DeclarativeUiRuntimeValues>()
        .set(
            "options",
            UiValue::list([
                UiValue::object([
                    ("value", UiValue::from("one")),
                    ("text", UiValue::from("One")),
                ]),
                UiValue::object([
                    ("value", UiValue::from("two")),
                    ("text", UiValue::from("Two")),
                ]),
            ]),
        );
    mark_dirty(&mut app, DeclarativeBindingKind::Select, select_entity);
    app.update();

    assert_eq!(
        app.world()
            .get::<Select>(select_entity)
            .map(|select| select.options.len()),
        Some(2)
    );
}

#[test]
fn dynamic_class_updates_and_restores_node_style() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_class_bindings);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Node::default(),
            DeclarativeLocalState(HashMap::from([(
                "selected".to_string(),
                UiValue::from(true),
            )])),
            DeclarativeClassBindings {
                base_class: "w-[10px]".to_string(),
                bindings: vec![DeclarativeClassBinding::Conditional {
                    class_name: "w-[20px]".to_string(),
                    condition: DeclarativeConditionExpr::Binding("selected".to_string()),
                }],
                resolved_class: String::new(),
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Class, entity);

    app.update();
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<Node>()
            .map(|node| node.width),
        Some(Val::Px(20.0))
    );
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<DeclarativeClassBindings>()
            .map(|binding| binding.resolved_class.as_str()),
        Some("w-[10px] w-[20px]")
    );

    app.world_mut()
        .entity_mut(entity)
        .get_mut::<DeclarativeLocalState>()
        .expect("local state")
        .0
        .insert("selected".to_string(), UiValue::from(false));
    mark_dirty(&mut app, DeclarativeBindingKind::Class, entity);

    app.update();
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<Node>()
            .map(|node| node.width),
        Some(Val::Px(10.0))
    );
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<DeclarativeClassBindings>()
            .map(|binding| binding.resolved_class.as_str()),
        Some("w-[10px]")
    );
}

#[test]
fn dynamic_class_waits_for_materialized_node_before_capturing_baseline() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_class_bindings);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeLocalState(HashMap::from([(
                "selected".to_string(),
                UiValue::from(true),
            )])),
            DeclarativeClassBindings {
                base_class: "w-[10px]".to_string(),
                bindings: vec![DeclarativeClassBinding::Conditional {
                    class_name: "w-[20px]".to_string(),
                    condition: DeclarativeConditionExpr::Binding("selected".to_string()),
                }],
                resolved_class: String::new(),
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Class, entity);

    app.update();
    assert!(
        app.world()
            .entity(entity)
            .get::<DeclarativeClassBaseline>()
            .is_none()
    );

    app.world_mut().entity_mut(entity).insert(Node::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Class, entity);
    app.update();
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<Node>()
            .map(|node| node.width),
        Some(Val::Px(20.0))
    );
}

#[test]
fn runtime_expr_class_binding_resolves_string_and_array_values() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_class_bindings);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Node::default(),
            DeclarativeLocalState(HashMap::from([(
                "selected".to_string(),
                UiValue::from(true),
            )])),
            DeclarativeClassBindings {
                base_class: "w-[10px]".to_string(),
                bindings: vec![DeclarativeClassBinding::RuntimeExpr {
                    expr: DeclarativeRuntimeExpr::ArrayLiteral(vec![
                        DeclarativeRuntimeExpr::Literal(crate::DeclarativeLiteral::String(
                            "h-[12px]".to_string(),
                        )),
                        DeclarativeRuntimeExpr::Conditional {
                            condition: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                "selected".to_string(),
                            )),
                            then_expr: Box::new(DeclarativeRuntimeExpr::Literal(
                                crate::DeclarativeLiteral::String("w-[20px]".to_string()),
                            )),
                            else_expr: Box::new(DeclarativeRuntimeExpr::Literal(
                                crate::DeclarativeLiteral::String(String::new()),
                            )),
                        },
                    ]),
                }],
                resolved_class: String::new(),
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Class, entity);

    app.update();
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<Node>()
            .map(|node| (node.width, node.height)),
        Some((Val::Px(20.0), Val::Px(12.0)))
    );
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<DeclarativeClassBindings>()
            .map(|binding| binding.resolved_class.as_str()),
        Some("w-[10px] h-[12px] w-[20px]")
    );
}

#[test]
fn node_style_binding_sync_writes_numeric_left_and_top() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_node_style_bindings);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Node::default(),
            DeclarativeNodeStyleBindingComponent(DeclarativeNodeStyleBinding {
                left: Some(DeclarativeRuntimeExpr::BindingPath(
                    "popup.left".to_string(),
                )),
                top: Some(DeclarativeRuntimeExpr::BindingPath("popup.top".to_string())),
            }),
            DeclarativeRootViewModel(UiValue::object([(
                "popup",
                UiValue::object([("left", UiValue::from(96.0)), ("top", UiValue::from(32.0))]),
            )])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Style, entity);

    app.update();

    let node = app.world().entity(entity).get::<Node>().expect("node");
    assert_eq!(node.left, Val::Px(96.0));
    assert_eq!(node.top, Val::Px(32.0));
}

#[test]
fn node_style_binding_sync_ignores_missing_or_non_numeric_values() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_node_style_bindings);
    init_dirty_resources(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Node {
                left: Val::Px(18.0),
                top: Val::Px(44.0),
                ..default()
            },
            DeclarativeNodeStyleBindingComponent(DeclarativeNodeStyleBinding {
                left: Some(DeclarativeRuntimeExpr::BindingPath(
                    "popup.left".to_string(),
                )),
                top: Some(DeclarativeRuntimeExpr::BindingPath("popup.top".to_string())),
            }),
            DeclarativeRootViewModel(UiValue::object([(
                "popup",
                UiValue::object([("left", UiValue::from("bad")), ("top", UiValue::from(true))]),
            )])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Style, entity);

    app.update();

    let node = app.world().entity(entity).get::<Node>().expect("node");
    assert_eq!(node.left, Val::Px(18.0));
    assert_eq!(node.top, Val::Px(44.0));
}

#[test]
fn runtime_expression_reads_rect_fields_and_anchor_popup() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_node_style_bindings);
    init_dirty_resources(&mut app);

    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "anchor",
            UiValue::object([
                ("left", UiValue::from(140.0)),
                ("top", UiValue::from(80.0)),
                ("right", UiValue::from(264.0)),
                ("bottom", UiValue::from(204.0)),
                ("x", UiValue::from(140.0)),
                ("y", UiValue::from(80.0)),
                ("width", UiValue::from(124.0)),
                ("height", UiValue::from(124.0)),
            ]),
        );
    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "shell",
            UiValue::object([
                ("left", UiValue::from(100.0)),
                ("top", UiValue::from(40.0)),
                ("right", UiValue::from(700.0)),
                ("bottom", UiValue::from(440.0)),
                ("x", UiValue::from(100.0)),
                ("y", UiValue::from(40.0)),
                ("width", UiValue::from(600.0)),
                ("height", UiValue::from(400.0)),
            ]),
        );

    let entity = app
        .world_mut()
        .spawn((
            Node::default(),
            DeclarativeNodeStyleBindingComponent(DeclarativeNodeStyleBinding {
                left: Some(DeclarativeRuntimeExpr::FieldAccess {
                    base: Box::new(DeclarativeRuntimeExpr::AnchorPopup {
                        anchor_rect: Box::new(DeclarativeRuntimeExpr::GetBoundingClientRect {
                            target_path: "popup.anchor_ref".to_string(),
                        }),
                        shell_rect: Box::new(DeclarativeRuntimeExpr::GetBoundingClientRect {
                            target_path: "grid_shell_ref".to_string(),
                        }),
                        popup_width: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(196),
                        )),
                        popup_min_height: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(148),
                        )),
                        gap: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(10),
                        )),
                        margin: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(12),
                        )),
                    }),
                    field: "left".to_string(),
                }),
                top: Some(DeclarativeRuntimeExpr::FieldAccess {
                    base: Box::new(DeclarativeRuntimeExpr::AnchorPopup {
                        anchor_rect: Box::new(DeclarativeRuntimeExpr::GetBoundingClientRect {
                            target_path: "popup.anchor_ref".to_string(),
                        }),
                        shell_rect: Box::new(DeclarativeRuntimeExpr::GetBoundingClientRect {
                            target_path: "grid_shell_ref".to_string(),
                        }),
                        popup_width: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(196),
                        )),
                        popup_min_height: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(148),
                        )),
                        gap: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(10),
                        )),
                        margin: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                            DeclarativeNumber::I32(12),
                        )),
                    }),
                    field: "top".to_string(),
                }),
            }),
            DeclarativeRootViewModel(UiValue::object([
                ("grid_shell_ref", UiValue::from("shell")),
                (
                    "popup",
                    UiValue::object([("anchor_ref", UiValue::from("anchor"))]),
                ),
            ])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Style, entity);

    app.update();

    let node = app.world().entity(entity).get::<Node>().expect("node");
    assert_eq!(node.left, Val::Px(174.0));
    assert_eq!(node.top, Val::Px(40.0));
}

#[test]
fn root_computed_locals_resolve_through_style_binding() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_node_style_bindings);
    init_dirty_resources(&mut app);

    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "anchor",
            UiValue::object([
                ("left", UiValue::from(140.0)),
                ("top", UiValue::from(80.0)),
                ("right", UiValue::from(264.0)),
                ("bottom", UiValue::from(204.0)),
                ("x", UiValue::from(140.0)),
                ("y", UiValue::from(80.0)),
                ("width", UiValue::from(124.0)),
                ("height", UiValue::from(124.0)),
            ]),
        );
    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "shell",
            UiValue::object([
                ("left", UiValue::from(100.0)),
                ("top", UiValue::from(40.0)),
                ("right", UiValue::from(700.0)),
                ("bottom", UiValue::from(440.0)),
                ("x", UiValue::from(100.0)),
                ("y", UiValue::from(40.0)),
                ("width", UiValue::from(600.0)),
                ("height", UiValue::from(400.0)),
            ]),
        );

    let entity = app
        .world_mut()
        .spawn((
            Node::default(),
            DeclarativeNodeStyleBindingComponent(DeclarativeNodeStyleBinding {
                left: Some(DeclarativeRuntimeExpr::BindingPath(
                    "popupPos.left".to_string(),
                )),
                top: Some(DeclarativeRuntimeExpr::BindingPath(
                    "popupPos.top".to_string(),
                )),
            }),
            DeclarativeRootComputedLocals(std::collections::HashMap::from([(
                "popupPos".to_string(),
                DeclarativeRuntimeExpr::AnchorPopup {
                    anchor_rect: Box::new(DeclarativeRuntimeExpr::GetBoundingClientRect {
                        target_path: "popup.anchor_ref".to_string(),
                    }),
                    shell_rect: Box::new(DeclarativeRuntimeExpr::GetBoundingClientRect {
                        target_path: "grid_shell_ref".to_string(),
                    }),
                    popup_width: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                        DeclarativeNumber::I32(196),
                    )),
                    popup_min_height: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                        DeclarativeNumber::I32(148),
                    )),
                    gap: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                        DeclarativeNumber::I32(10),
                    )),
                    margin: Box::new(DeclarativeRuntimeExpr::NumberLiteral(
                        DeclarativeNumber::I32(12),
                    )),
                },
            )])),
            DeclarativeRootViewModel(UiValue::object([
                ("grid_shell_ref", UiValue::from("shell")),
                (
                    "popup",
                    UiValue::object([("anchor_ref", UiValue::from("anchor"))]),
                ),
            ])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Style, entity);

    app.update();

    let node = app.world().entity(entity).get::<Node>().expect("node");
    assert_eq!(node.left, Val::Px(174.0));
    assert_eq!(node.top, Val::Px(40.0));
}

#[test]
fn block_computed_locals_support_props_math_and_object_return() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, sync_declarative_node_style_bindings);
    init_dirty_resources(&mut app);

    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "anchor",
            UiValue::object([
                ("left", UiValue::from(620.0)),
                ("top", UiValue::from(240.0)),
                ("right", UiValue::from(744.0)),
                ("bottom", UiValue::from(364.0)),
                ("x", UiValue::from(620.0)),
                ("y", UiValue::from(240.0)),
                ("width", UiValue::from(124.0)),
                ("height", UiValue::from(124.0)),
            ]),
        );
    app.world_mut()
        .resource_mut::<DeclarativeRefRects>()
        .set_rect(
            "shell",
            UiValue::object([
                ("left", UiValue::from(100.0)),
                ("top", UiValue::from(40.0)),
                ("right", UiValue::from(700.0)),
                ("bottom", UiValue::from(440.0)),
                ("x", UiValue::from(100.0)),
                ("y", UiValue::from(40.0)),
                ("width", UiValue::from(600.0)),
                ("height", UiValue::from(400.0)),
            ]),
        );

    let entity = app
        .world_mut()
        .spawn((
            Node::default(),
            DeclarativeNodeStyleBindingComponent(DeclarativeNodeStyleBinding {
                left: Some(DeclarativeRuntimeExpr::BindingPath(
                    "popupPos.left".to_string(),
                )),
                top: Some(DeclarativeRuntimeExpr::BindingPath(
                    "popupPos.top".to_string(),
                )),
            }),
            DeclarativeRootComputedLocals(std::collections::HashMap::from([(
                "popupPos".to_string(),
                DeclarativeRuntimeExpr::Block(vec![
                    DeclarativeRuntimeStmt::Const {
                        name: "anchorRect".to_string(),
                        expr: DeclarativeRuntimeExpr::GetBoundingClientRect {
                            target_path: "props.popup.anchor_ref".to_string(),
                        },
                    },
                    DeclarativeRuntimeStmt::Const {
                        name: "shellRect".to_string(),
                        expr: DeclarativeRuntimeExpr::GetBoundingClientRect {
                            target_path: "props.grid_shell_ref".to_string(),
                        },
                    },
                    DeclarativeRuntimeStmt::Const {
                        name: "anchorLeftLocal".to_string(),
                        expr: DeclarativeRuntimeExpr::Binary {
                            left: Box::new(DeclarativeRuntimeExpr::FieldAccess {
                                base: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "anchorRect".to_string(),
                                )),
                                field: "left".to_string(),
                            }),
                            op: DeclarativeBinaryOp::Subtract,
                            right: Box::new(DeclarativeRuntimeExpr::FieldAccess {
                                base: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "shellRect".to_string(),
                                )),
                                field: "left".to_string(),
                            }),
                        },
                    },
                    DeclarativeRuntimeStmt::Const {
                        name: "anchorTopLocal".to_string(),
                        expr: DeclarativeRuntimeExpr::Binary {
                            left: Box::new(DeclarativeRuntimeExpr::FieldAccess {
                                base: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "anchorRect".to_string(),
                                )),
                                field: "top".to_string(),
                            }),
                            op: DeclarativeBinaryOp::Subtract,
                            right: Box::new(DeclarativeRuntimeExpr::FieldAccess {
                                base: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "shellRect".to_string(),
                                )),
                                field: "top".to_string(),
                            }),
                        },
                    },
                    DeclarativeRuntimeStmt::Const {
                        name: "preferredLeft".to_string(),
                        expr: DeclarativeRuntimeExpr::Binary {
                            left: Box::new(DeclarativeRuntimeExpr::Binary {
                                left: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "anchorLeftLocal".to_string(),
                                )),
                                op: DeclarativeBinaryOp::Add,
                                right: Box::new(DeclarativeRuntimeExpr::FieldAccess {
                                    base: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                        "anchorRect".to_string(),
                                    )),
                                    field: "width".to_string(),
                                }),
                            }),
                            op: DeclarativeBinaryOp::Add,
                            right: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                "props.popup.gap".to_string(),
                            )),
                        },
                    },
                    DeclarativeRuntimeStmt::Const {
                        name: "canOpenRight".to_string(),
                        expr: DeclarativeRuntimeExpr::Binary {
                            left: Box::new(DeclarativeRuntimeExpr::Binary {
                                left: Box::new(DeclarativeRuntimeExpr::Binary {
                                    left: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                        "preferredLeft".to_string(),
                                    )),
                                    op: DeclarativeBinaryOp::Add,
                                    right: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                        "props.popup.width".to_string(),
                                    )),
                                }),
                                op: DeclarativeBinaryOp::Add,
                                right: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "props.popup.margin".to_string(),
                                )),
                            }),
                            op: DeclarativeBinaryOp::LessThanOrEqual,
                            right: Box::new(DeclarativeRuntimeExpr::FieldAccess {
                                base: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                    "shellRect".to_string(),
                                )),
                                field: "width".to_string(),
                            }),
                        },
                    },
                    DeclarativeRuntimeStmt::Const {
                        name: "left".to_string(),
                        expr: DeclarativeRuntimeExpr::Conditional {
                            condition: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                "canOpenRight".to_string(),
                            )),
                            then_expr: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                "preferredLeft".to_string(),
                            )),
                            else_expr: Box::new(DeclarativeRuntimeExpr::MathMax {
                                args: vec![
                                    DeclarativeRuntimeExpr::Binary {
                                        left: Box::new(DeclarativeRuntimeExpr::Binary {
                                            left: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                                "anchorLeftLocal".to_string(),
                                            )),
                                            op: DeclarativeBinaryOp::Subtract,
                                            right: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                                "props.popup.width".to_string(),
                                            )),
                                        }),
                                        op: DeclarativeBinaryOp::Subtract,
                                        right: Box::new(DeclarativeRuntimeExpr::BindingPath(
                                            "props.popup.gap".to_string(),
                                        )),
                                    },
                                    DeclarativeRuntimeExpr::BindingPath(
                                        "props.popup.margin".to_string(),
                                    ),
                                ],
                            }),
                        },
                    },
                    DeclarativeRuntimeStmt::Return(DeclarativeRuntimeExpr::ObjectLiteral(vec![
                        (
                            "left".to_string(),
                            DeclarativeRuntimeExpr::BindingPath("left".to_string()),
                        ),
                        (
                            "top".to_string(),
                            DeclarativeRuntimeExpr::MathMin {
                                args: vec![
                                    DeclarativeRuntimeExpr::MathMax {
                                        args: vec![
                                            DeclarativeRuntimeExpr::BindingPath(
                                                "anchorTopLocal".to_string(),
                                            ),
                                            DeclarativeRuntimeExpr::BindingPath(
                                                "props.popup.margin".to_string(),
                                            ),
                                        ],
                                    },
                                    DeclarativeRuntimeExpr::MathMax {
                                        args: vec![
                                            DeclarativeRuntimeExpr::Binary {
                                                left: Box::new(DeclarativeRuntimeExpr::Binary {
                                                    left: Box::new(
                                                        DeclarativeRuntimeExpr::FieldAccess {
                                                            base: Box::new(
                                                                DeclarativeRuntimeExpr::BindingPath(
                                                                    "shellRect".to_string(),
                                                                ),
                                                            ),
                                                            field: "height".to_string(),
                                                        },
                                                    ),
                                                    op: DeclarativeBinaryOp::Subtract,
                                                    right: Box::new(
                                                        DeclarativeRuntimeExpr::BindingPath(
                                                            "props.popup.min_height".to_string(),
                                                        ),
                                                    ),
                                                }),
                                                op: DeclarativeBinaryOp::Subtract,
                                                right: Box::new(
                                                    DeclarativeRuntimeExpr::BindingPath(
                                                        "props.popup.margin".to_string(),
                                                    ),
                                                ),
                                            },
                                            DeclarativeRuntimeExpr::BindingPath(
                                                "props.popup.margin".to_string(),
                                            ),
                                        ],
                                    },
                                ],
                            },
                        ),
                    ])),
                ]),
            )])),
            DeclarativeRootViewModel(UiValue::object([
                ("grid_shell_ref", UiValue::from("shell")),
                (
                    "popup",
                    UiValue::object([
                        ("anchor_ref", UiValue::from("anchor")),
                        ("width", UiValue::from(196.0)),
                        ("min_height", UiValue::from(148.0)),
                        ("gap", UiValue::from(10.0)),
                        ("margin", UiValue::from(12.0)),
                    ]),
                ),
            ])),
        ))
        .id();
    app.world_mut()
        .entity_mut(entity)
        .insert(DeclarativeBindingDeps::default());
    mark_dirty(&mut app, DeclarativeBindingKind::Style, entity);

    app.update();

    let node = app.world().entity(entity).get::<Node>().expect("node");
    assert_eq!(node.left, Val::Px(314.0));
    assert_eq!(node.top, Val::Px(200.0));
}

#[test]
fn static_ref_materializes_resolved_ref() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, materialize_declarative_refs);

    let entity = app
        .world_mut()
        .spawn(DeclarativeRefBinding(DeclarativeRefSource::Static(
            "inventory.grid_shell".to_string(),
        )))
        .id();

    app.update();

    assert_eq!(
        app.world()
            .entity(entity)
            .get::<DeclarativeResolvedRef>()
            .map(|value| value.0.as_str()),
        Some("inventory.grid_shell")
    );
}

#[test]
fn bound_ref_materializes_resolved_ref_from_view_model() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>()
        .add_systems(Update, materialize_declarative_refs);

    let entity = app
        .world_mut()
        .spawn((
            DeclarativeRefBinding(DeclarativeRefSource::Binding("entry.tile_ref".to_string())),
            DeclarativeRootViewModel(UiValue::object([(
                "entry",
                UiValue::object([("tile_ref", UiValue::from("inventory.tile.3"))]),
            )])),
        ))
        .id();

    app.update();

    assert_eq!(
        app.world()
            .entity(entity)
            .get::<DeclarativeResolvedRef>()
            .map(|value| value.0.as_str()),
        Some("inventory.tile.3")
    );
}

#[test]
fn runtime_path_resolves_props_root_and_nested_fields() {
    let mut app = App::new();
    app.init_resource::<DeclarativeUiRuntimeValues>()
        .init_resource::<DeclarativeRefRects>();

    let entity = app
        .world_mut()
        .spawn(DeclarativeRootViewModel(UiValue::object([
            ("grid_shell_ref", UiValue::from("inventory.grid_shell")),
            (
                "popup",
                UiValue::object([
                    ("anchor_ref", UiValue::from("inventory.item.plasma_cutter")),
                    ("width", UiValue::from(196.0)),
                ]),
            ),
        ])))
        .id();

    let mut system_state: SystemState<(
        Query<&ChildOf>,
        Query<&DeclarativeLocalState>,
        Query<&DeclarativeRootComputedLocals>,
        Query<&DeclarativeRootViewModel>,
        Res<DeclarativeUiRuntimeValues>,
        Res<DeclarativeRefRects>,
    )> = SystemState::new(app.world_mut());
    let Ok((parents, states, computed, roots, values, ref_rects)) = system_state.get(app.world())
    else {
        panic!("system state should resolve runtime path dependencies");
    };

    assert_eq!(
        resolve_runtime_path(
            entity, "props", &parents, &states, &computed, &roots, &values, &ref_rects,
        ),
        Some(UiValue::object([
            ("grid_shell_ref", UiValue::from("inventory.grid_shell")),
            (
                "popup",
                UiValue::object([
                    ("anchor_ref", UiValue::from("inventory.item.plasma_cutter")),
                    ("width", UiValue::from(196.0)),
                ]),
            ),
        ]))
    );

    assert_eq!(
        resolve_runtime_path(
            entity,
            "props.popup.anchor_ref",
            &parents,
            &states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        ),
        Some(UiValue::from("inventory.item.plasma_cutter"))
    );
}

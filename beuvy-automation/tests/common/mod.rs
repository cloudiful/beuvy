#![allow(dead_code)]

use beuvy_automation::{UiAutomationPlugin, UiTestId};
use beuvy_declarative::DeclarativeResolvedRef;
use beuvy_runtime::button::{Button, ButtonType, DisabledButton};
use beuvy_runtime::input::{InputField, InputType, TextEditState, UndoStack};
use beuvy_runtime::link::Link;
use beuvy_runtime::select::{Select, SelectOptionState, SelectPanel};
use bevy::prelude::*;

pub fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(UiAutomationPlugin);
    app
}

pub fn spawn_button(app: &mut App, ref_id: &str, name: &str) -> Entity {
    app.world_mut()
        .spawn((
            Button {
                name: name.to_string(),
                button_type: ButtonType::Button,
            },
            DeclarativeResolvedRef(ref_id.to_string()),
        ))
        .id()
}

pub fn spawn_test_id_button(app: &mut App, test_id: &str, name: &str) -> Entity {
    app.world_mut()
        .spawn((
            Button {
                name: name.to_string(),
                button_type: ButtonType::Button,
            },
            UiTestId(test_id.to_string()),
        ))
        .id()
}

pub fn spawn_link(app: &mut App, ref_id: &str, name: &str, href: &str) -> Entity {
    app.world_mut()
        .spawn((
            Link {
                name: name.to_string(),
                href: href.to_string(),
            },
            DeclarativeResolvedRef(ref_id.to_string()),
        ))
        .id()
}

pub fn spawn_input(
    app: &mut App,
    ref_id: &str,
    name: &str,
    input_type: InputType,
    value: &str,
) -> Entity {
    app.world_mut()
        .spawn((
            input_field(name, input_type, value),
            DeclarativeResolvedRef(ref_id.to_string()),
        ))
        .id()
}

pub fn input_field(name: &str, input_type: InputType, value: &str) -> InputField {
    InputField {
        name: name.to_string(),
        input_type,
        checked: false,
        placeholder: String::new(),
        viewport_entity: None,
        text_entity: None,
        selection_entity: None,
        caret_entity: None,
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

pub struct SelectFixture {
    pub root: Entity,
    pub panel: Entity,
    pub trigger: Entity,
}

pub fn spawn_select(
    app: &mut App,
    ref_id: &str,
    name: &str,
    value: &str,
    options: &[(&str, bool)],
) -> SelectFixture {
    let world = app.world_mut();
    let panel = world.spawn((Node::default(), SelectPanel)).id();
    let trigger = world
        .spawn(Button {
            name: format!("{name}_trigger"),
            button_type: ButtonType::Button,
        })
        .id();
    let states = options
        .iter()
        .map(|(option_value, disabled)| {
            let entity = world
                .spawn(Button {
                    name: format!("{name}-{option_value}"),
                    button_type: ButtonType::Button,
                })
                .id();
            if *disabled {
                world.entity_mut(entity).insert(DisabledButton);
            }
            SelectOptionState {
                entity,
                value: (*option_value).to_string(),
                text: (*option_value).to_string(),
                localized_text: None,
                localized_text_format: None,
                disabled: *disabled,
            }
        })
        .collect();
    let root = world
        .spawn((
            Node::default(),
            Select {
                name: name.to_string(),
                value: value.to_string(),
                initial_value: value.to_string(),
                options: states,
                panel,
                trigger,
                chevron_glyph: Entity::PLACEHOLDER,
                open: false,
                disabled: false,
            },
            DeclarativeResolvedRef(ref_id.to_string()),
        ))
        .id();
    SelectFixture {
        root,
        panel,
        trigger,
    }
}

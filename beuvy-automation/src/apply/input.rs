use crate::action::UiEffect;
use crate::lookup::input_value;
use beuvy_runtime::input::{
    InputField, InputRuntimeValue, InputSubmitMessage, InputType, InputValueChangedMessage,
};
use bevy::prelude::*;

pub(super) fn set_value(world: &mut World, entity: Entity, value: &str) -> UiEffect {
    let Some(field) = world.get::<InputField>(entity) else {
        return UiEffect::Unsupported;
    };
    if !field.is_text_like() && !field.is_checkable() {
        return UiEffect::Unsupported;
    }
    if let Some(mut field) = world.get_mut::<InputField>(entity) {
        if field.input_type == InputType::Checkbox {
            field.checked = value.eq_ignore_ascii_case("true");
        } else {
            field.set_value(value);
        }
    }
    push_input_changed(world, entity);
    UiEffect::ValueSet {
        value: current_input_value(world, entity),
    }
}

pub(super) fn type_text(world: &mut World, entity: Entity, text: &str) -> UiEffect {
    let Some(field) = world.get::<InputField>(entity) else {
        return UiEffect::Unsupported;
    };
    if !field.is_text_like() {
        return UiEffect::Unsupported;
    }
    if let Some(mut field) = world.get_mut::<InputField>(entity) {
        let combined = format!("{}{}", field.value(), text);
        field.set_value(combined);
    }
    push_input_changed(world, entity);
    UiEffect::TextTyped {
        value: current_input_value(world, entity),
    }
}

pub(super) fn toggle_input(world: &mut World, entity: Entity) -> UiEffect {
    if let Some(mut field) = world.get_mut::<InputField>(entity) {
        match field.input_type {
            InputType::Checkbox => field.checked = !field.checked,
            InputType::Radio => field.checked = true,
            _ => {}
        }
    }
    push_input_changed(world, entity);
    let checked = world
        .get::<InputField>(entity)
        .map(|field| field.checked)
        .unwrap_or(false);
    UiEffect::Toggled { checked }
}

pub(super) fn submit(world: &mut World, entity: Entity) -> UiEffect {
    let Some(field) = world.get::<InputField>(entity) else {
        return UiEffect::Unsupported;
    };
    let message = InputSubmitMessage {
        entity,
        name: field.name.clone(),
    };
    if let Some(mut messages) = world.get_resource_mut::<Messages<InputSubmitMessage>>() {
        messages.write(message);
        return UiEffect::Submitted;
    }
    UiEffect::Unsupported
}

fn current_input_value(world: &World, entity: Entity) -> String {
    world
        .get::<InputField>(entity)
        .map(input_value)
        .unwrap_or_default()
}

fn push_input_changed(world: &mut World, entity: Entity) {
    let message = match world.get::<InputField>(entity) {
        Some(field) => InputValueChangedMessage {
            entity,
            name: field.name.clone(),
            value: field.value().to_string(),
            runtime_value: runtime_value(field),
        },
        None => return,
    };
    if let Some(mut messages) = world.get_resource_mut::<Messages<InputValueChangedMessage>>() {
        messages.write(message);
    }
}

fn runtime_value(field: &InputField) -> InputRuntimeValue {
    match field.input_type {
        InputType::Checkbox => InputRuntimeValue::Bool(field.checked),
        InputType::Radio => InputRuntimeValue::Text(field.value().to_string()),
        InputType::Number | InputType::Range => field
            .numeric_value()
            .map(|value| InputRuntimeValue::Number(value as f64))
            .unwrap_or_else(|| InputRuntimeValue::Text(field.value().to_string())),
        InputType::Text | InputType::Textarea | InputType::Password => {
            InputRuntimeValue::Text(field.value().to_string())
        }
    }
}

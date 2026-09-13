use crate::action::UiEffect;
use crate::lookup::find_select;
use beuvy_runtime::select::{Select, SelectValueChangedMessage};
use bevy::prelude::*;

pub(super) fn toggle_select(world: &mut World, select_entity: Entity) -> UiEffect {
    let open = world
        .get::<Select>(select_entity)
        .map(|select| select.open)
        .unwrap_or(false);
    set_select_open(world, select_entity, !open)
}

pub(super) fn set_select_open_by_target(world: &mut World, entity: Entity, open: bool) -> UiEffect {
    match find_select(world, entity) {
        Some((select_entity, _)) => set_select_open(world, select_entity, open),
        None => UiEffect::Unsupported,
    }
}

pub(super) fn set_select_open(world: &mut World, select_entity: Entity, open: bool) -> UiEffect {
    let panel = match world.get::<Select>(select_entity) {
        Some(select) if select.open == open => {
            return if open {
                UiEffect::Opened
            } else {
                UiEffect::Closed
            };
        }
        Some(select) => select.panel,
        None => return UiEffect::Unsupported,
    };
    if let Some(mut select) = world.get_mut::<Select>(select_entity) {
        select.open = open;
    }
    if let Some(mut node) = world.get_mut::<Node>(panel) {
        node.display = if open { Display::Flex } else { Display::None };
    }
    if open {
        UiEffect::Opened
    } else {
        UiEffect::Closed
    }
}

pub(super) fn select_value(world: &mut World, entity: Entity, value: &str) -> UiEffect {
    let Some((select_entity, select)) = find_select(world, entity) else {
        return UiEffect::Unsupported;
    };
    let Some(option) = select.options.iter().find(|option| option.value == value) else {
        return UiEffect::Unsupported;
    };
    if option.disabled {
        return UiEffect::Disabled;
    }
    if select.value != value {
        if let Some(mut current) = world.get_mut::<Select>(select_entity) {
            current.value = value.to_string();
        }
        if let Some(mut messages) = world.get_resource_mut::<Messages<SelectValueChangedMessage>>()
        {
            messages.write(SelectValueChangedMessage {
                entity: select_entity,
                name: select.name.clone(),
                value: value.to_string(),
            });
        }
    }
    let _ = set_select_open(world, select_entity, false);
    UiEffect::Selected {
        value: value.to_string(),
    }
}

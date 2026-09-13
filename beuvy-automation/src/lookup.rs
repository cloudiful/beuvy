use beuvy_declarative::DeclarativeExplicitDisabled;
use beuvy_runtime::button::DisabledButton;
use beuvy_runtime::input::{DisabledInput, InputField, InputType};
use beuvy_runtime::link::DisabledLink;
use beuvy_runtime::select::Select;
use bevy::prelude::*;
use bevy::ui::ScrollPosition;

pub(crate) fn is_disabled(world: &World, entity: Entity) -> bool {
    world.get::<DisabledButton>(entity).is_some()
        || world.get::<DisabledInput>(entity).is_some()
        || world.get::<DisabledLink>(entity).is_some()
        || world
            .get::<DeclarativeExplicitDisabled>(entity)
            .is_some_and(|disabled| disabled.0)
        || world
            .get::<Select>(entity)
            .is_some_and(|select| select.disabled)
}

pub(crate) fn input_value(field: &InputField) -> String {
    match field.input_type {
        InputType::Checkbox => field.checked.to_string(),
        _ => field.value().to_string(),
    }
}

/// Resolves the `Select` component addressed directly, through its trigger, or
/// through its panel.
pub(crate) fn find_select(world: &mut World, entity: Entity) -> Option<(Entity, Select)> {
    if let Some(select) = world.get::<Select>(entity) {
        return Some((entity, select.clone()));
    }
    let mut query = world.query::<(Entity, &Select)>();
    query
        .iter(world)
        .find(|(_, select)| select.trigger == entity || select.panel == entity)
        .map(|(select_entity, select)| (select_entity, select.clone()))
}

/// Resolves the owning `Select` and option value when `entity` is one of its option rows.
pub(crate) fn find_select_option(
    world: &mut World,
    entity: Entity,
) -> Option<(Entity, Select, String)> {
    let mut query = world.query::<(Entity, &Select)>();
    for (select_entity, select) in query.iter(world) {
        if let Some(option) = select.options.iter().find(|option| option.entity == entity) {
            return Some((select_entity, select.clone(), option.value.clone()));
        }
    }
    None
}

/// Walks up `ChildOf` until a scrollable ancestor is found.
pub(crate) fn scroll_target(world: &World, entity: Entity) -> Option<Entity> {
    let mut current = Some(entity);
    while let Some(candidate) = current {
        if world.get::<ScrollPosition>(candidate).is_some() {
            return Some(candidate);
        }
        current = world
            .get::<ChildOf>(candidate)
            .map(|parent| parent.parent());
    }
    None
}

use super::input::toggle_input;
use super::select::{select_value, toggle_select};
use crate::action::UiEffect;
use crate::lookup::{find_select, find_select_option};
use beuvy_runtime::button::{Button, ButtonClickMessage};
use beuvy_runtime::input::InputField;
use beuvy_runtime::link::{Link, LinkActivatedMessage};
use bevy::prelude::*;

pub(super) fn activate(world: &mut World, entity: Entity) -> UiEffect {
    if let Some((select_entity, _)) = find_select(world, entity) {
        return toggle_select(world, select_entity);
    }
    if let Some((select_entity, _, value)) = find_select_option(world, entity) {
        return select_value(world, select_entity, &value);
    }
    if let Some(button) = world.get::<Button>(entity) {
        let button = button.clone();
        if let Some(mut messages) = world.get_resource_mut::<Messages<ButtonClickMessage>>() {
            messages.write(ButtonClickMessage { button, entity });
            return UiEffect::Activated;
        }
        return UiEffect::Unsupported;
    }
    if let Some(link) = world.get::<Link>(entity) {
        let name = link.name.clone();
        let href = link.href.clone();
        if let Some(mut messages) = world.get_resource_mut::<Messages<LinkActivatedMessage>>() {
            messages.write(LinkActivatedMessage { entity, name, href });
            return UiEffect::LinkActivated;
        }
        return UiEffect::Unsupported;
    }
    if world
        .get::<InputField>(entity)
        .is_some_and(InputField::is_checkable)
    {
        return toggle_input(world, entity);
    }
    UiEffect::Unsupported
}

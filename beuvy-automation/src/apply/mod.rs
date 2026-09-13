mod activate;
mod input;
mod select;

use self::activate::activate;
use self::input::{set_value, submit, toggle_input, type_text};
use self::select::{select_value, set_select_open_by_target};
use crate::action::{UiAction, UiActionJournal, UiActionRequest, UiEffect};
use crate::lookup::{is_disabled, scroll_target};
use crate::registry::UiRefRegistry;
use crate::selector::UiSelector;
use beuvy_runtime::input::InputField;
use bevy::prelude::*;
use bevy::ui::ScrollPosition;

pub(crate) fn apply_ui_action_requests(world: &mut World) {
    let requests = drain_requests(world);
    if requests.is_empty() {
        return;
    }
    for request in requests {
        let _ = apply_ui_action(world, &request.selector, request.action);
    }
}

/// Resolves, applies, and journals one action synchronously.
///
/// Shared by the message-driven pipeline and the BRP handler so both surfaces
/// report the same [`UiEffect`] for identical requests.
pub(crate) fn apply_ui_action(
    world: &mut World,
    selector: &UiSelector,
    action: UiAction,
) -> UiEffect {
    let target = resolve_target(world, selector);
    let effect = match target {
        Some(entity) => apply_action(world, entity, &action),
        None => UiEffect::Unresolved,
    };
    if let Some(mut journal) = world.get_resource_mut::<UiActionJournal>() {
        journal.record(target, action, effect.clone());
    }
    effect
}

fn drain_requests(world: &mut World) -> Vec<UiActionRequest> {
    world
        .get_resource_mut::<Messages<UiActionRequest>>()
        .map(|mut messages| messages.drain().collect())
        .unwrap_or_default()
}

fn resolve_target(world: &World, selector: &UiSelector) -> Option<Entity> {
    world
        .get_resource::<UiRefRegistry>()?
        .find(selector)
        .map(|entry| entry.entity)
}

fn apply_action(world: &mut World, entity: Entity, action: &UiAction) -> UiEffect {
    if !matches!(action, UiAction::WaitUntil { .. }) && is_disabled(world, entity) {
        return UiEffect::Disabled;
    }
    match action {
        UiAction::Activate => activate(world, entity),
        UiAction::Open => set_select_open_by_target(world, entity, true),
        UiAction::Close => set_select_open_by_target(world, entity, false),
        UiAction::Select { value } => select_value(world, entity, value),
        UiAction::SetValue { value } => set_value(world, entity, value),
        UiAction::TypeText { text } => type_text(world, entity, text),
        UiAction::Press { key } => press(world, entity, key),
        UiAction::Scroll { dx, dy } => scroll(world, entity, *dx, *dy),
        UiAction::Submit => submit(world, entity),
        UiAction::WaitUntil { .. } => UiEffect::Ready,
    }
}

fn press(world: &mut World, entity: Entity, key: &str) -> UiEffect {
    match key.to_ascii_lowercase().as_str() {
        "enter" | "return" => {
            if world.get::<InputField>(entity).is_some() {
                submit(world, entity)
            } else {
                activate(world, entity)
            }
        }
        "space" | "spacebar" | " " => {
            if world
                .get::<InputField>(entity)
                .is_some_and(InputField::is_checkable)
            {
                toggle_input(world, entity)
            } else if world.get::<InputField>(entity).is_some() {
                type_text(world, entity, " ")
            } else {
                activate(world, entity)
            }
        }
        "escape" | "esc" => set_select_open_by_target(world, entity, false),
        _ => UiEffect::Unsupported,
    }
}

fn scroll(world: &mut World, entity: Entity, dx: f32, dy: f32) -> UiEffect {
    let Some(target) = scroll_target(world, entity) else {
        return UiEffect::Unsupported;
    };
    if let Some(mut position) = world.get_mut::<ScrollPosition>(target) {
        position.0.x += dx;
        position.0.y += dy;
        return UiEffect::Scrolled { dx, dy };
    }
    UiEffect::Unsupported
}

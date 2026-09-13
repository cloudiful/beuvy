use crate::action::{UiActionJournal, UiEffect};
use crate::lookup::{find_select, input_value, is_disabled};
use crate::registry::UiRefRegistry;
use crate::selector::UiSelector;
use beuvy_declarative::DeclarativeRefRects;
use beuvy_runtime::focus::UiFocused;
use beuvy_runtime::input::InputField;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

/// Screen-space rectangle in logical pixels, sourced from declarative ref rects
/// when available and from `ComputedNode`/`UiGlobalTransform` otherwise.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "automation", derive(serde::Serialize, serde::Deserialize))]
pub struct UiBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Structured, coordinate-free state read for a resolved target.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "automation", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSnapshot {
    pub target: UiSelector,
    pub role: Option<String>,
    pub visible: bool,
    pub enabled: bool,
    pub focused: bool,
    pub open: Option<bool>,
    pub value: Option<String>,
    pub bounds: Option<UiBounds>,
    pub emitted_actions: Vec<UiEffect>,
}

pub(crate) fn build_snapshot(world: &mut World, selector: &UiSelector) -> Option<UiSnapshot> {
    let (entity, role, ref_id) = {
        let registry = world.get_resource::<UiRefRegistry>()?;
        let entry = registry.find(selector)?;
        (entry.entity, entry.role.clone(), entry.ref_id.clone())
    };

    let select = find_select(world, entity);
    let role = role.or_else(|| select.as_ref().map(|_| "select".to_string()));
    let open = select.as_ref().map(|(_, select)| select.open);
    let value = select
        .as_ref()
        .map(|(_, select)| select.value.clone())
        .or_else(|| world.get::<InputField>(entity).map(input_value));
    let visible = is_visible(world, entity);
    let enabled = !is_disabled(world, entity);
    let focused = world.get::<UiFocused>(entity).is_some();
    let bounds = ref_id
        .as_deref()
        .and_then(|ref_id| ref_bounds(world, ref_id))
        .or_else(|| layout_bounds(world, entity));
    let emitted_actions = world
        .get_resource::<UiActionJournal>()
        .map(|journal| journal.effects_for(entity))
        .unwrap_or_default();

    Some(UiSnapshot {
        target: selector.clone(),
        role,
        visible,
        enabled,
        focused,
        open,
        value,
        bounds,
        emitted_actions,
    })
}

fn is_visible(world: &World, entity: Entity) -> bool {
    world
        .get::<Node>(entity)
        .is_none_or(|node| node.display != Display::None)
        && world
            .get::<Visibility>(entity)
            .is_none_or(|visibility| !matches!(visibility, Visibility::Hidden))
}

fn ref_bounds(world: &World, ref_id: &str) -> Option<UiBounds> {
    let value = world
        .get_resource::<DeclarativeRefRects>()?
        .get_rect(ref_id)?;
    Some(UiBounds {
        x: value.field("x")?.number()? as f32,
        y: value.field("y")?.number()? as f32,
        width: value.field("width")?.number()? as f32,
        height: value.field("height")?.number()? as f32,
    })
}

fn layout_bounds(world: &World, entity: Entity) -> Option<UiBounds> {
    let computed = world.get::<ComputedNode>(entity)?;
    let transform = world.get::<UiGlobalTransform>(entity)?;
    let (_, _, translation) = transform.to_scale_angle_translation();
    let size = computed.size() * computed.inverse_scale_factor();
    Some(UiBounds {
        x: translation.x - size.x * 0.5,
        y: translation.y - size.y * 0.5,
        width: size.x,
        height: size.y,
    })
}

use crate::action::{UiActionJournal, UiEffect};
use crate::lookup::{find_select, input_value, is_disabled};
use crate::plugin::UiFrameCounter;
use crate::registry::{UiRefEntry, UiRefRegistry};
use crate::selector::UiSelector;
use beuvy_declarative::DeclarativeRefRects;
use beuvy_runtime::focus::UiFocused;
use beuvy_runtime::input::InputField;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, GlobalZIndex, UiGlobalTransform, ZIndex};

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
///
/// `bounds` is only meaningful after layout has run at least once: on a fresh
/// app (`frames_elapsed == 0`) it is typically `None` (or zero-sized), and a
/// zero-sized node is indistinguishable from a not-yet-laid-out one. Callers
/// must wait ≥1–2 frames (or use `WaitUntil`) and must not guess settle state
/// from the bounds themselves.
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
    /// Rotation in radians, from `UiGlobalTransform::to_scale_angle_translation`.
    ///
    /// `None` when the bounds came from `DeclarativeRefRects` (which carries no
    /// rotation) or when the entity has no `UiGlobalTransform`.
    pub rotation: Option<f32>,
    /// Explicit stacking order: `GlobalZIndex` when present, else `ZIndex`.
    ///
    /// Bevy's `ZIndex` is a sibling-local integer with no `Local/Global` enum:
    /// `ZIndex` orders siblings while `GlobalZIndex` escapes the implicit
    /// hierarchy order and wins.
    /// `None` means neither component is present (effective draw order `0`,
    /// deliberately kept distinct from an explicit `Some(0)`).
    pub z_index: Option<i32>,
    /// Frames elapsed since `UiAutomationPlugin` started, read from
    /// `UiFrameCounter`. Read-only settle hint: `0` means layout has likely not
    /// run yet, so `bounds` may be `None`/zero. Never drives actions.
    pub frames_elapsed: u64,
    pub emitted_actions: Vec<UiEffect>,
}

pub(crate) fn build_snapshot(world: &mut World, selector: &UiSelector) -> Option<UiSnapshot> {
    let (entity, role, ref_id) = {
        let registry = world.get_resource::<UiRefRegistry>()?;
        let entry = registry.find(selector)?;
        (entry.entity, entry.role.clone(), entry.ref_id.clone())
    };
    Some(build_snapshot_inner(
        world,
        selector.clone(),
        entity,
        role,
        ref_id,
    ))
}

/// Most-specific [`UiSelector`] addressing `entry` through the public surface.
///
/// Entries carrying neither `ref_id`/`test_id` nor `role`/`name` (only a
/// declarative `node_id`, which [`UiSelector`] cannot express) yield an empty
/// selector, which never matches anything.
///
/// Only the `automation`-gated tree export calls this outside tests, hence the
/// feature-scoped `dead_code` allowance for default builds.
#[cfg_attr(not(feature = "automation"), allow(dead_code))]
pub(crate) fn selector_for_entry(entry: &UiRefEntry) -> UiSelector {
    UiSelector {
        test_id: entry.test_id.clone(),
        ref_id: entry.ref_id.clone(),
        role: entry.role.clone(),
        name: entry.name.clone(),
    }
}

/// Snapshot core shared by the single-target read and the whole-tree export.
///
/// Returns `None` for entries no [`UiSelector`] can address (see
/// [`selector_for_entry`]); the tree export skips those and reports them as
/// `skipped`.
#[cfg_attr(not(feature = "automation"), allow(dead_code))]
pub(crate) fn build_snapshot_for_entry(
    world: &mut World,
    entry: &UiRefEntry,
) -> Option<UiSnapshot> {
    let target = selector_for_entry(entry);
    if target.is_empty() {
        return None;
    }
    Some(build_snapshot_inner(
        world,
        target,
        entry.entity,
        entry.role.clone(),
        entry.ref_id.clone(),
    ))
}

fn build_snapshot_inner(
    world: &mut World,
    target: UiSelector,
    entity: Entity,
    role: Option<String>,
    ref_id: Option<String>,
) -> UiSnapshot {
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
    let ref_hit = ref_id
        .as_deref()
        .and_then(|ref_id| ref_bounds(world, ref_id));
    let rotation = if ref_hit.is_some() {
        None
    } else {
        world
            .get::<UiGlobalTransform>(entity)
            .map(|transform| transform.to_scale_angle_translation().1)
    };
    let bounds = ref_hit.or_else(|| layout_bounds(world, entity));
    let z_index = world
        .get::<GlobalZIndex>(entity)
        .map(|index| index.0)
        .or_else(|| world.get::<ZIndex>(entity).map(|index| index.0));
    let frames_elapsed = world
        .get_resource::<UiFrameCounter>()
        .map(|counter| counter.0)
        .unwrap_or(0);
    let emitted_actions = world
        .get_resource::<UiActionJournal>()
        .map(|journal| journal.effects_for(entity))
        .unwrap_or_default();

    UiSnapshot {
        target,
        role,
        visible,
        enabled,
        focused,
        open,
        value,
        bounds,
        rotation,
        z_index,
        frames_elapsed,
        emitted_actions,
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::UiHandle;
    use crate::plugin::UiAutomationPlugin;
    use beuvy_declarative::{DeclarativeRefRects, DeclarativeResolvedRef, UiValue};
    use beuvy_runtime::button::{Button, ButtonType};

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAutomationPlugin);
        app
    }

    fn spawn_button(app: &mut App, ref_id: &str) -> Entity {
        app.world_mut()
            .spawn((
                Button {
                    name: ref_id.to_string(),
                    button_type: ButtonType::Button,
                },
                DeclarativeResolvedRef(ref_id.to_string()),
            ))
            .id()
    }

    fn set_ref_rect(app: &mut App, ref_id: &str) {
        app.init_resource::<DeclarativeRefRects>();
        app.world_mut()
            .resource_mut::<DeclarativeRefRects>()
            .set_rect(
                ref_id,
                UiValue::object([
                    ("x", UiValue::from(10.0)),
                    ("y", UiValue::from(20.0)),
                    ("width", UiValue::from(120.0)),
                    ("height", UiValue::from(32.0)),
                ]),
            );
    }

    fn snapshot(app: &mut App, ref_id: &str) -> UiSnapshot {
        UiHandle::from_ref_id(ref_id)
            .snapshot(app.world_mut())
            .expect("snapshot")
    }

    #[test]
    fn rotation_reports_layout_angle_without_ref_rects() {
        let mut app = test_app();
        let entity = spawn_button(&mut app, "save");
        app.world_mut()
            .entity_mut(entity)
            .insert(UiGlobalTransform::from(bevy::math::Affine2::from_angle(
                0.5,
            )));
        app.update();

        let snapshot = snapshot(&mut app, "save");
        assert!(snapshot.bounds.is_none());
        let rotation = snapshot.rotation.expect("rotation");
        assert!((rotation - 0.5).abs() < 1e-5, "rotation={rotation}");
    }

    #[test]
    fn rotation_is_none_without_transform() {
        let mut app = test_app();
        spawn_button(&mut app, "save");
        app.update();

        let snapshot = snapshot(&mut app, "save");
        assert!(snapshot.bounds.is_none());
        assert_eq!(snapshot.rotation, None);
    }

    #[test]
    fn rotation_is_none_on_ref_rect_path() {
        let mut app = test_app();
        set_ref_rect(&mut app, "save");
        let entity = spawn_button(&mut app, "save");
        app.world_mut()
            .entity_mut(entity)
            .insert(UiGlobalTransform::from(bevy::math::Affine2::from_angle(
                0.5,
            )));
        app.update();

        let snapshot = snapshot(&mut app, "save");
        assert!(snapshot.bounds.is_some());
        assert_eq!(snapshot.rotation, None);
    }

    #[test]
    fn z_index_prefers_global_over_local() {
        let mut app = test_app();
        spawn_button(&mut app, "plain");
        let local = spawn_button(&mut app, "local");
        let both = spawn_button(&mut app, "both");
        app.world_mut().entity_mut(local).insert(ZIndex(3));
        app.world_mut()
            .entity_mut(both)
            .insert((ZIndex(1), GlobalZIndex(5)));
        app.update();

        assert_eq!(snapshot(&mut app, "plain").z_index, None);
        assert_eq!(snapshot(&mut app, "local").z_index, Some(3));
        assert_eq!(snapshot(&mut app, "both").z_index, Some(5));
    }

    #[test]
    fn frames_elapsed_counts_plugin_updates() {
        let mut app = test_app();
        spawn_button(&mut app, "save");
        app.update();
        app.update();

        assert_eq!(snapshot(&mut app, "save").frames_elapsed, 2);
    }

    #[test]
    fn tree_entry_addresses_registry_targets() {
        let mut app = test_app();
        spawn_button(&mut app, "save");
        app.update();

        let entry = {
            let registry = app.world().resource::<UiRefRegistry>();
            registry
                .find(&UiSelector::ref_id("save"))
                .expect("entry")
                .clone()
        };
        let via_entry = build_snapshot_for_entry(app.world_mut(), &entry).expect("entry snapshot");
        let via_handle = UiHandle::from_ref_id("save")
            .snapshot(app.world_mut())
            .expect("handle snapshot");
        // Same entity state through both paths; only the echoed selector differs:
        // the tree reports the entry's full identity, the handle echoes its query.
        assert_eq!(
            via_entry.target,
            UiSelector {
                test_id: None,
                ref_id: Some("save".to_string()),
                role: Some("button".to_string()),
                name: Some("save".to_string()),
            }
        );
        let without_target = |snapshot: UiSnapshot| {
            let UiSnapshot {
                target: _,
                role,
                visible,
                enabled,
                focused,
                open,
                value,
                bounds,
                rotation,
                z_index,
                frames_elapsed,
                emitted_actions,
            } = snapshot;
            (
                role,
                visible,
                enabled,
                focused,
                open,
                value,
                bounds,
                rotation,
                z_index,
                frames_elapsed,
                emitted_actions,
            )
        };
        assert_eq!(without_target(via_entry), without_target(via_handle));
    }

    #[test]
    fn tree_entry_skips_selector_less_targets() {
        let mut app = test_app();
        app.update();

        let entry = UiRefEntry {
            entity: Entity::PLACEHOLDER,
            ref_id: None,
            test_id: None,
            node_id: Some("0/1".to_string()),
            role: None,
            name: None,
        };
        assert!(selector_for_entry(&entry).is_empty());
        assert!(build_snapshot_for_entry(app.world_mut(), &entry).is_none());
    }
}

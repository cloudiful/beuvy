use super::{
    DeclarativeLocalState, DeclarativeUiBuildContext, spawn_declarative_ui_tree_collect_slots,
};
use crate::{ast::DeclarativeUiAsset, value::UiValue};
use bevy::prelude::*;
use std::mem::discriminant;

#[derive(Component, Clone, Debug)]
#[require(Node)]
pub struct LiveUi {
    pub handle: Handle<DeclarativeUiAsset>,
    pub context: DeclarativeUiBuildContext,
}

impl LiveUi {
    pub fn new(handle: Handle<DeclarativeUiAsset>, context: DeclarativeUiBuildContext) -> Self {
        Self { handle, context }
    }
}

#[derive(Component)]
pub(super) struct MountedUi {
    asset: AssetId<DeclarativeUiAsset>,
    root: Entity,
}

pub(super) fn sync_live_ui(
    mut commands: Commands,
    assets: Res<Assets<DeclarativeUiAsset>>,
    mut events: MessageReader<AssetEvent<DeclarativeUiAsset>>,
    hosts: Query<(Entity, Ref<LiveUi>, Option<&MountedUi>)>,
    roots: Query<(&ChildOf, Option<&DeclarativeLocalState>)>,
    detached: Query<(Entity, &MountedUi), Without<LiveUi>>,
) {
    let owned_root = |host, mount: &MountedUi| {
        roots
            .get(mount.root)
            .is_ok_and(|(parent, _)| parent.parent() == host)
    };
    for (host, mount) in &detached {
        if owned_root(host, mount) {
            commands.entity(mount.root).despawn();
        }
        commands.entity(host).remove::<MountedUi>();
    }
    let modified = events
        .read()
        .filter_map(|event| match event {
            AssetEvent::Modified { id } => Some(*id),
            _ => None,
        })
        .collect::<std::collections::HashSet<_>>();
    for (host, live, mounted) in &hosts {
        let id = live.handle.id();
        let previous = mounted.filter(|mount| owned_root(host, mount));
        let same_asset = previous.is_some_and(|mount| mount.asset == id);
        if same_asset && !live.is_changed() && !modified.contains(&id) {
            continue;
        }
        let Some(asset) = assets.get(id) else {
            continue;
        };
        let mut context = live.context.clone();
        let old = previous
            .filter(|_| same_asset)
            .and_then(|mount| roots.get(mount.root).ok()?.1);
        let mut locals = context.local_state_values().clone();
        let mut state = std::collections::HashMap::new();
        for assignment in &asset.root_state {
            let name = &assignment.name;
            let default = UiValue::from_literal(&assignment.value);
            let value = old
                .and_then(|state| state.0.get(name))
                .or_else(|| locals.get(name))
                .filter(|value| match (*value, &default) {
                    (UiValue::Number(a), UiValue::Number(b)) => discriminant(a) == discriminant(b),
                    (a, b) => discriminant(a) == discriminant(b),
                })
                .cloned()
                .unwrap_or(default);
            locals.insert(name.clone(), value.clone());
            state.insert(name.clone(), value);
        }
        context = context.with_local_state(locals);
        if let Some(previous) = previous {
            commands.entity(previous.root).despawn();
        }
        commands.entity(host).with_children(|parent| {
            let (root, _) = spawn_declarative_ui_tree_collect_slots(parent, asset, context);
            if !state.is_empty() {
                parent
                    .commands()
                    .entity(root)
                    .insert(DeclarativeLocalState(state));
            }
            parent
                .commands()
                .entity(host)
                .insert(MountedUi { asset: id, root });
        });
    }
}

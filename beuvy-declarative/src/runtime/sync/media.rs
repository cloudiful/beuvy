use super::resolve::resolve_runtime_path;
use crate::runtime::state::{
    DeclarativeBindingKind, DeclarativeDirtyBindings, DeclarativeImageAltBinding,
    DeclarativeImageBindingState, DeclarativeImageSrcBinding, DeclarativeLinkBindingState,
    DeclarativeLinkHrefBinding, DeclarativeLocalState, DeclarativeRefRects,
    DeclarativeRootComputedLocals, DeclarativeRootViewModel, DeclarativeUiRuntimeValues,
};
use beuvy_runtime::link::Link;
use bevy::prelude::*;
use bevy::ui::widget::ImageNode;

pub(crate) fn sync_declarative_image_bindings(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    mut images: Query<(
        Entity,
        Option<&DeclarativeImageSrcBinding>,
        Option<&DeclarativeImageAltBinding>,
        Option<&mut ImageNode>,
        Option<&mut Name>,
        Option<&mut DeclarativeImageBindingState>,
    )>,
) {
    for entity in dirty.entities(DeclarativeBindingKind::Image) {
        let Ok((entity, src_binding, alt_binding, image_node, name, state)) =
            images.get_mut(entity)
        else {
            continue;
        };
        let next_src = src_binding.and_then(|binding| {
            resolve_runtime_path(
                entity,
                &binding.0,
                &parents,
                &local_states,
                &computed,
                &roots,
                &values,
                &ref_rects,
            )
            .and_then(|value| value.text().map(str::to_string))
        });
        let next_alt = alt_binding.and_then(|binding| {
            resolve_runtime_path(
                entity,
                &binding.0,
                &parents,
                &local_states,
                &computed,
                &roots,
                &values,
                &ref_rects,
            )
            .and_then(|value| value.text().map(str::to_string))
        });

        if let (Some(src), Some(mut image_node)) = (next_src.clone(), image_node)
            && state.as_ref().and_then(|state| state.last_src.as_ref()) != Some(&src)
        {
            image_node.image = asset_server.load(src);
        }

        if let (Some(alt), Some(mut name)) = (next_alt.clone(), name)
            && state.as_ref().and_then(|state| state.last_alt.as_ref()) != Some(&alt)
        {
            *name = Name::new(if alt.trim().is_empty() {
                "image".to_string()
            } else {
                alt
            });
        }

        if let Some(mut state) = state {
            state.last_src = next_src;
            state.last_alt = next_alt;
        } else {
            commands
                .entity(entity)
                .insert(DeclarativeImageBindingState {
                    last_src: next_src,
                    last_alt: next_alt,
                });
        }
    }
}

pub(crate) fn sync_declarative_link_bindings(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    mut links: Query<(
        Entity,
        &DeclarativeLinkHrefBinding,
        &mut Link,
        Option<&mut DeclarativeLinkBindingState>,
    )>,
) {
    for entity in dirty.entities(DeclarativeBindingKind::Link) {
        let Ok((entity, binding, mut link, state)) = links.get_mut(entity) else {
            continue;
        };
        let next_href = resolve_runtime_path(
            entity,
            &binding.0,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        )
        .and_then(|value| value.text().map(str::to_string));

        if let Some(href) = next_href.clone()
            && state.as_ref().and_then(|state| state.last_href.as_ref()) != Some(&href)
        {
            link.href = href;
        }

        if let Some(mut state) = state {
            state.last_href = next_href;
        } else {
            commands.entity(entity).insert(DeclarativeLinkBindingState {
                last_href: next_href,
            });
        }
    }
}

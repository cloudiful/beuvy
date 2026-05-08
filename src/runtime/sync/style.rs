use super::evaluate_runtime_expr;
use crate::runtime::state::{
    DeclarativeBindingKind, DeclarativeDirtyBindings, DeclarativeLocalState,
    DeclarativeNodeStyleBindingComponent, DeclarativeNodeStyleBindingState, DeclarativeRefRects,
    DeclarativeRootComputedLocals, DeclarativeRootViewModel, DeclarativeUiRuntimeValues,
};
use bevy::prelude::*;
use bevy::ui::Val;

pub(crate) fn sync_declarative_node_style_bindings(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    mut nodes: Query<(
        Entity,
        &DeclarativeNodeStyleBindingComponent,
        &mut Node,
        Option<&mut DeclarativeNodeStyleBindingState>,
    )>,
    parents: Query<&ChildOf>,
    states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    values: Res<DeclarativeUiRuntimeValues>,
    ref_rects: Res<DeclarativeRefRects>,
) {
    for entity in dirty.entities(DeclarativeBindingKind::Style) {
        let Ok((entity, binding, mut node, state)) = nodes.get_mut(entity) else {
            continue;
        };
        let left_value = binding.0.left.as_ref().and_then(|expr| {
            evaluate_runtime_expr(
                entity,
                expr,
                &parents,
                &states,
                &computed,
                &roots,
                &values,
                &ref_rects,
                &mut Vec::new(),
            )
        });
        let top_value = binding.0.top.as_ref().and_then(|expr| {
            evaluate_runtime_expr(
                entity,
                expr,
                &parents,
                &states,
                &computed,
                &roots,
                &values,
                &ref_rects,
                &mut Vec::new(),
            )
        });
        let next_left = left_value.as_ref().and_then(|value| value.number());
        let next_top = top_value.as_ref().and_then(|value| value.number());

        if let Some(left) = next_left {
            node.left = Val::Px(left as f32);
        }
        if let Some(top) = next_top {
            node.top = Val::Px(top as f32);
        }

        if let Some(mut state) = state {
            state.last_left = next_left;
            state.last_top = next_top;
        } else {
            commands
                .entity(entity)
                .insert(DeclarativeNodeStyleBindingState {
                    last_left: next_left,
                    last_top: next_top,
                });
        }
    }
}

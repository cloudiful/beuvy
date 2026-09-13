use super::resolve::resolve_runtime_condition;
use crate::runtime::state::{
    DeclarativeBindingKind, DeclarativeDirtyBindings, DeclarativeLocalState, DeclarativeRefRects,
    DeclarativeRootComputedLocals, DeclarativeRootViewModel, DeclarativeShowExpr,
    DeclarativeUiRuntimeValues,
};
use bevy::prelude::*;

pub(crate) fn sync_declarative_visibility(
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    mut query: Query<(Entity, &DeclarativeShowExpr, &mut Visibility)>,
) {
    for entity in dirty.entities(DeclarativeBindingKind::Visibility) {
        let Ok((entity, binding, mut visibility)) = query.get_mut(entity) else {
            continue;
        };
        let shown = resolve_runtime_condition(
            entity,
            &binding.0,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        );
        let next = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next {
            *visibility = next;
        }
    }
}

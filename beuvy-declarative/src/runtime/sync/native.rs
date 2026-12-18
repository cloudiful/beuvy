use crate::runtime::state::*;
use crate::{NativeBinding, NativePropKind, NativeProps, NativeRegistry, native::PropSource};
use bevy::prelude::*;

pub(crate) fn sync_native_bindings(
    mut commands: Commands,
    registry: Res<NativeRegistry>,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    parents: Query<&ChildOf>,
    states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    rects: Res<DeclarativeRefRects>,
    bindings: Query<(&NativeBinding, Option<&NativeProps>)>,
) {
    'entities: for entity in dirty.entities(DeclarativeBindingKind::Native) {
        let Ok((binding, previous)) = bindings.get(entity) else {
            continue;
        };
        let mut props = NativeProps::default();
        for prop in binding.spec.props {
            let Some(source) = binding.props.get(prop.name) else {
                continue;
            };
            let value = match source {
                PropSource::Literal(value) => value.clone(),
                PropSource::Path(path) => {
                    let Some(value) = super::resolve_runtime_path(
                        entity, path, &parents, &states, &computed, &roots, &values, &rects,
                    ) else {
                        continue 'entities;
                    };
                    value
                }
            };
            let valid = match prop.kind {
                NativePropKind::Boolean => value.bool().is_some(),
                NativePropKind::String | NativePropKind::Enum(_) => {
                    value.text().is_some_and(|s| prop.kind.accepts_literal(s))
                }
                NativePropKind::Number => value.number().is_some_and(f64::is_finite),
            };
            if !valid {
                warn!("Invalid binding for {}.{}", binding.spec.name, prop.name);
                continue 'entities;
            }
            props.0.insert(prop.name, value);
        }
        if previous != Some(&props) {
            registry.apply(&mut commands.entity(entity), binding.spec, props);
        }
    }
}

use crate::{
    NativeBinding, NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeUiComponent,
    NativeUiSet,
};
use beuvy_runtime::transition::{Transition, TransitionEffect, TransitionPlugin};
use bevy::prelude::*;

impl NativeUiComponent for Transition {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "UiTransition",
        events: &[],
        slots: &["default"],
        props: &[
            NativeProp {
                name: "show",
                kind: NativePropKind::Boolean,
                required: true,
                default: None,
            },
            NativeProp {
                name: "duration",
                kind: NativePropKind::Number,
                required: false,
                default: Some("200"),
            },
            NativeProp {
                name: "effect",
                kind: NativePropKind::Enum(&["fade", "slide", "scale"]),
                required: false,
                default: Some("fade"),
            },
        ],
    };

    fn from_props(props: &NativeProps) -> Self {
        Self {
            show: props.boolean("show").unwrap_or(false),
            duration_ms: props
                .number("duration")
                .unwrap_or(200.0)
                .clamp(0.0, f32::MAX as f64) as f32,
            effect: match props.string("effect") {
                Some("slide") => TransitionEffect::Slide,
                Some("scale") => TransitionEffect::Scale,
                _ => TransitionEffect::Fade,
            },
        }
    }
}

pub(crate) fn register(registry: &crate::NativeRegistry) {
    registry.register::<Transition>().unwrap();
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<TransitionPlugin>() {
        app.add_plugins(TransitionPlugin);
    }
    app.add_systems(Update, hide_pending.after(NativeUiSet::SyncProps));
}

fn hide_pending(
    mut commands: Commands,
    bindings: Query<(Entity, &NativeBinding), (Added<NativeBinding>, Without<Transition>)>,
) {
    for (entity, binding) in &bindings {
        if binding.spec == Transition::SPEC {
            commands.entity(entity).insert(Transition::default());
        }
    }
}

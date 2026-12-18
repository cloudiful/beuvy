use crate::{
    NativeBinding, NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeUiComponent,
    NativeUiEvent, NativeUiSet,
};
use beuvy_runtime::{
    navigation::{FocusScope, NavigationPlugin},
    overlay::{Overlay, OverlayDismiss, OverlayPlugin},
};
use bevy::prelude::*;

const fn flag(name: &'static str, default: bool) -> NativeProp {
    NativeProp {
        name,
        kind: NativePropKind::Boolean,
        required: false,
        default: Some(if default { "true" } else { "false" }),
    }
}

impl NativeUiComponent for FocusScope {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "FocusScope",
        props: &[flag("autofocus", false), flag("wrap", true)],
        events: &[],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            autofocus: props.boolean("autofocus").unwrap(),
            wrap: props.boolean("wrap").unwrap(),
        }
    }
}

impl NativeUiComponent for Overlay {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Overlay",
        props: &[
            flag("open", false),
            flag("dismissOnEscape", true),
            flag("dismissOnOutside", true),
        ],
        events: &["dismiss"],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            open: props.boolean("open").unwrap(),
            dismiss_on_escape: props.boolean("dismissOnEscape").unwrap(),
            dismiss_on_outside: props.boolean("dismissOnOutside").unwrap(),
        }
    }
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<OverlayPlugin>() {
        app.add_plugins(OverlayPlugin);
    }
    if !app.is_plugin_added::<NavigationPlugin>() {
        app.add_plugins(NavigationPlugin);
    }
    app.add_systems(
        Update,
        (guard_pending_overlays, forward_dismiss)
            .after(NativeUiSet::SyncProps)
            .before(NativeUiSet::DispatchEvents),
    );
}

fn guard_pending_overlays(
    mut commands: Commands,
    bindings: Query<(Entity, &NativeBinding), (Added<NativeBinding>, Without<Overlay>)>,
) {
    for (entity, binding) in &bindings {
        if binding.spec == Overlay::SPEC {
            commands.entity(entity).insert(Overlay::default());
        }
    }
}

fn forward_dismiss(
    mut dismiss: MessageReader<OverlayDismiss>,
    mut events: MessageWriter<NativeUiEvent>,
) {
    for request in dismiss.read() {
        events.write(NativeUiEvent {
            entity: request.entity,
            name: "dismiss",
        });
    }
}

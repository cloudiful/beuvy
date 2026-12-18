use crate::{
    NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeUiComponent, NativeUiEvent,
    NativeUiSet,
};
use beuvy_runtime::drag::{DragCancelled, DragPlugin, DragSource, DropAccepted, DropTarget};
use bevy::prelude::*;

const DISABLED: NativeProp = NativeProp {
    name: "disabled",
    kind: NativePropKind::Boolean,
    required: false,
    default: Some("false"),
};

const fn string(name: &'static str) -> NativeProp {
    NativeProp {
        name,
        kind: NativePropKind::String,
        required: true,
        default: None,
    }
}

impl NativeUiComponent for DragSource {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "DragSource",
        props: &[string("id"), string("kind"), DISABLED],
        events: &["cancel"],
        slots: &["default"],
    };

    fn from_props(props: &NativeProps) -> Self {
        Self {
            id: props.string("id").unwrap().to_owned(),
            kind: props.string("kind").unwrap().to_owned(),
            disabled: props.boolean("disabled").unwrap(),
        }
    }
}

impl NativeUiComponent for DropTarget {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "DropTarget",
        props: &[string("accepts"), DISABLED],
        events: &["drop"],
        slots: &["default"],
    };

    fn from_props(props: &NativeProps) -> Self {
        Self {
            accepts: props.string("accepts").unwrap().to_owned(),
            disabled: props.boolean("disabled").unwrap(),
        }
    }
}

pub(crate) fn register(registry: &crate::NativeRegistry) {
    registry.register::<DragSource>().unwrap();
    registry.register::<DropTarget>().unwrap();
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<DragPlugin>() {
        app.add_plugins(DragPlugin);
    }
    app.add_systems(
        Update,
        forward
            .after(NativeUiSet::SyncProps)
            .before(NativeUiSet::DispatchEvents),
    );
}

fn forward(
    mut drops: MessageReader<DropAccepted>,
    mut cancellations: MessageReader<DragCancelled>,
    mut events: MessageWriter<NativeUiEvent>,
) {
    for accepted in drops.read() {
        events.write(NativeUiEvent {
            entity: accepted.target,
            name: "drop",
        });
    }
    for cancelled in cancellations.read() {
        events.write(NativeUiEvent {
            entity: cancelled.source,
            name: "cancel",
        });
    }
}

use crate::{
    NativeBinding, NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeSlot,
    NativeUiComponent, NativeUiEvent, NativeUiSet,
};
use beuvy_components::floating::*;
use beuvy_runtime::overlay::Overlay;
use bevy::prelude::*;

const TEXT: NativeProp = NativeProp {
    name: "text",
    kind: NativePropKind::String,
    required: false,
    default: None,
};

impl NativeUiComponent for Dialog {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Dialog",
        props: &[NativeProp {
            name: "open",
            kind: NativePropKind::Boolean,
            required: false,
            default: Some("false"),
        }],
        events: &["dismiss"],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            open: props.boolean("open").unwrap_or(false),
        }
    }
}

impl NativeUiComponent for Tooltip {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Tooltip",
        props: &[TEXT],
        events: &[],
        slots: &["default", "trigger", "content"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            text: props.string("text").unwrap_or_default().into(),
        }
    }
}

impl NativeUiComponent for Popover {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Popover",
        props: &[],
        events: &[],
        slots: Tooltip::SPEC.slots,
    };
    fn from_props(_: &NativeProps) -> Self {
        Self
    }
}

impl NativeUiComponent for ContextMenu {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "ContextMenu",
        ..Popover::SPEC
    };
    fn from_props(_: &NativeProps) -> Self {
        Self
    }
}

impl NativeUiComponent for Toast {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Toast",
        props: &[
            TEXT,
            NativeProp {
                name: "timeout",
                kind: NativePropKind::Number,
                required: false,
                default: Some("3"),
            },
        ],
        events: &["timeout"],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            text: props.string("text").unwrap_or_default().into(),
            timeout: props.number("timeout").unwrap_or(3.) as f32,
        }
    }
}

pub(crate) fn register(registry: &crate::NativeRegistry) {
    registry.register::<Dialog>().unwrap();
    registry.register::<Tooltip>().unwrap();
    registry.register::<Popover>().unwrap();
    registry.register::<ContextMenu>().unwrap();
    registry.register::<Toast>().unwrap();
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<FloatingPlugin>() {
        app.add_plugins(FloatingPlugin);
    }
    app.configure_sets(
        Update,
        FloatingSet
            .after(NativeUiSet::SyncProps)
            .before(NativeUiSet::DispatchEvents),
    )
    .add_systems(
        Update,
        prepare.after(NativeUiSet::SyncProps).before(FloatingSet),
    )
    .add_systems(
        Update,
        forward
            .after(FloatingSet)
            .before(NativeUiSet::DispatchEvents),
    );
}

fn prepare(
    mut commands: Commands,
    slots: Query<(Entity, &NativeSlot, &ChildOf), Without<FloatingContent>>,
    triggers: Query<(), Or<(With<Tooltip>, With<Popover>, With<ContextMenu>)>>,
    pending: Query<(Entity, &NativeBinding), (Added<NativeBinding>, Without<Dialog>)>,
) {
    for (id, slot, parent) in &slots {
        if slot.0 == "content" && triggers.contains(parent.parent()) {
            commands.entity(id).insert(FloatingContent);
        }
    }
    for (id, binding) in &pending {
        if binding.spec == Dialog::SPEC {
            commands.entity(id).insert(Overlay::default());
        }
    }
}

fn forward(mut timeouts: MessageReader<ToastTimeout>, mut events: MessageWriter<NativeUiEvent>) {
    for timeout in timeouts.read() {
        events.write(NativeUiEvent {
            entity: timeout.entity,
            name: "timeout",
        });
    }
}

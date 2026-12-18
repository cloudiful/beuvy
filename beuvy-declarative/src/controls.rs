use crate::{
    NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeRegistry, NativeSlot,
    NativeUiComponent, NativeUiEvent, NativeUiSet,
};
use beuvy_components::controls::{Badge, ControlClicks, ControlsPlugin, Switch, Tab, Tabs};
use beuvy_runtime::{
    button::{ButtonClickMessage, DisabledButton},
    interaction_style::UiDisabled,
    theme::ComponentSize,
};
use bevy::{prelude::*, ui::UiSystems};

const fn prop(name: &'static str, kind: NativePropKind, default: &'static str) -> NativeProp {
    NativeProp {
        name,
        kind,
        required: false,
        default: Some(default),
    }
}

const SIZE: NativeProp = prop(
    "size",
    NativePropKind::Enum(&["small", "medium", "large"]),
    "medium",
);
const VARIANT: NativeProp = prop(
    "variant",
    NativePropKind::Enum(&["primary", "neutral", "danger", "success"]),
    "primary",
);
const DISABLED: NativeProp = prop("disabled", NativePropKind::Boolean, "false");

impl NativeUiComponent for Switch {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Switch",
        props: &[
            prop("checked", NativePropKind::Boolean, "false"),
            DISABLED,
            SIZE,
            VARIANT,
        ],
        events: &["change"],
        slots: &[],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            checked: props.boolean("checked").unwrap(),
            disabled: props.boolean("disabled").unwrap(),
            size: ComponentSize::parse(props.string("size").unwrap()),
            variant: props.string("variant").unwrap().into(),
        }
    }
}

impl NativeUiComponent for Badge {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Badge",
        props: &[SIZE, VARIANT],
        events: &[],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            size: ComponentSize::parse(props.string("size").unwrap()),
            variant: props.string("variant").unwrap().into(),
        }
    }
}

impl NativeUiComponent for Tabs {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Tabs",
        props: &[SIZE],
        events: &[],
        slots: &["header", "content", "default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            size: ComponentSize::parse(props.string("size").unwrap()),
        }
    }
}

impl NativeUiComponent for Tab {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Tab",
        props: &[
            prop("active", NativePropKind::Boolean, "false"),
            DISABLED,
            SIZE,
            VARIANT,
        ],
        events: &["select"],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            active: props.boolean("active").unwrap(),
            disabled: props.boolean("disabled").unwrap(),
            size: ComponentSize::parse(props.string("size").unwrap()),
            variant: props.string("variant").unwrap().into(),
        }
    }
}

pub(crate) fn register(registry: &NativeRegistry) {
    registry.register::<Switch>().unwrap();
    registry.register::<Badge>().unwrap();
    registry.register::<Tabs>().unwrap();
    registry.register::<Tab>().unwrap();
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<ControlsPlugin>() {
        app.add_plugins(ControlsPlugin);
    }
    app.add_systems(
        Update,
        forward
            .after(ControlClicks)
            .after(NativeUiSet::SyncProps)
            .before(NativeUiSet::DispatchEvents),
    )
    .add_systems(PostUpdate, layout_slots.before(UiSystems::Layout));
}

fn forward(
    mut clicks: MessageReader<ButtonClickMessage>,
    switches: Query<&Switch, (Without<DisabledButton>, Without<UiDisabled>)>,
    tabs: Query<&Tab, (Without<DisabledButton>, Without<UiDisabled>)>,
    mut events: MessageWriter<NativeUiEvent>,
) {
    for click in clicks.read() {
        let entity = click.entity;
        let name = if switches.get(entity).is_ok_and(|s| !s.disabled) {
            "change"
        } else if tabs.get(entity).is_ok_and(|t| !t.disabled) {
            "select"
        } else {
            continue;
        };
        events.write(NativeUiEvent { entity, name });
    }
}

fn layout_slots(
    mut groups: Query<(&Tabs, &Children, &mut Node), Or<(Changed<Tabs>, Changed<Children>)>>,
    mut slots: Query<(&NativeSlot, &mut Node), Without<Tabs>>,
) {
    for (tabs, children, mut root) in &mut groups {
        let mut named = false;
        for id in children.iter() {
            let Ok((slot, mut node)) = slots.get_mut(id) else {
                continue;
            };
            named = true;
            if slot.0 == "header" {
                node.flex_direction = FlexDirection::Row;
                node.column_gap = px(tabs.size.padding());
            } else {
                node.flex_direction = FlexDirection::Column;
            }
        }
        root.flex_direction = if named {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        };
    }
}

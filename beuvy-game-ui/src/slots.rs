use super::{Cooldown, number, sync_cooldown};
use beuvy_declarative::{
    NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeUiComponent, NativeUiEvent,
    NativeUiSet,
};
use beuvy_runtime::{
    button::{Button, ButtonClickMessage, DisabledButton},
    drag::{DragPlugin, DragSource, DropTarget},
    theme::{ComponentStyle, ComponentTheme},
};
use bevy::prelude::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub action: String,
    pub icon: String,
    pub image: String,
    pub count: Option<u32>,
    pub key_hint: String,
    pub disabled: bool,
    pub selected: bool,
    pub cooldown: Option<Cooldown>,
    pub drag_id: String,
    pub drag_kind: String,
    pub accepts: String,
}

const fn prop(name: &'static str, kind: NativePropKind) -> NativeProp {
    NativeProp {
        name,
        kind,
        required: false,
        default: None,
    }
}

const PROPS: &[NativeProp] = &[
    prop("action", NativePropKind::String),
    prop("icon", NativePropKind::String),
    prop("image", NativePropKind::String),
    number("count", false),
    prop("keyHint", NativePropKind::String),
    prop("disabled", NativePropKind::Boolean),
    prop("selected", NativePropKind::Boolean),
    number("remaining", false),
    number("duration", false),
    prop("dragId", NativePropKind::String),
    prop("dragKind", NativePropKind::String),
    prop("accepts", NativePropKind::String),
];

impl Slot {
    fn from_props(props: &NativeProps) -> Self {
        let string = |name| props.string(name).unwrap_or_default().to_owned();
        Self {
            action: string("action"),
            icon: string("icon"),
            image: string("image"),
            count: props.number("count").map(|v| v as u32),
            key_hint: string("keyHint"),
            disabled: props.boolean("disabled").unwrap_or_default(),
            selected: props.boolean("selected").unwrap_or_default(),
            cooldown: props.number("duration").map(|duration| {
                Cooldown::new(
                    props.number("remaining").unwrap_or_default() as f32,
                    duration as f32,
                )
            }),
            drag_id: string("dragId"),
            drag_kind: string("dragKind"),
            accepts: string("accepts"),
        }
    }
}

macro_rules! slot {
    ($name:ident) => {
        #[derive(Component, Clone, Debug, Default, PartialEq, Deref, DerefMut)]
        #[require(Node, ComponentStyle)]
        pub struct $name(pub Slot);

        impl $name {
            pub fn new(action: impl Into<String>) -> Self {
                Self(Slot {
                    action: action.into(),
                    ..default()
                })
            }
        }

        impl NativeUiComponent for $name {
            const SPEC: NativeComponentSpec = NativeComponentSpec {
                name: stringify!($name),
                props: PROPS,
                events: &["activate"],
                slots: &[],
            };
            fn from_props(props: &NativeProps) -> Self {
                Self(Slot::from_props(props))
            }
        }
    };
}

slot!(ItemSlot);
slot!(SkillSlot);

#[derive(Component)]
struct Parts {
    previous: Slot,
    icon: Entity,
    image: Entity,
    count: Entity,
    hint: Entity,
    bar: Entity,
}

pub(super) fn install(app: &mut App) {
    if !app.is_plugin_added::<DragPlugin>() {
        app.add_plugins(DragPlugin);
    }
    app.init_resource::<ComponentTheme>()
        .add_message::<ButtonClickMessage>()
        .add_systems(PostUpdate, sync_slots.before(sync_cooldown))
        .add_systems(
            PostUpdate,
            focus_slots
                .after(sync_slots)
                .after(beuvy_runtime::overlay::OverlaySet::Stack),
        );
}

fn focus_slots(
    theme: Res<ComponentTheme>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    mut slots: Query<(Entity, &mut Outline), With<Parts>>,
) {
    let Some(focus) = focus else { return };
    for (entity, mut outline) in &mut slots {
        let color = if focus.get() == Some(entity) {
            theme.accent
        } else {
            Color::NONE
        };
        if outline.color != color {
            outline.color = color;
        }
    }
}

pub(super) fn install_events(app: &mut App) {
    app.add_message::<NativeUiEvent>()
        .add_systems(Update, forward.before(NativeUiSet::DispatchEvents));
}

fn forward(
    mut clicks: MessageReader<ButtonClickMessage>,
    slots: Query<(), (With<Parts>, Without<DisabledButton>)>,
    mut events: MessageWriter<NativeUiEvent>,
) {
    for click in clicks.read().filter(|c| slots.contains(c.entity)) {
        events.write(NativeUiEvent {
            entity: click.entity,
            name: "activate",
        });
    }
}

fn click(
    event: On<PointerClick>,
    slots: Query<&Button, (With<Parts>, Without<DisabledButton>)>,
    mut clicks: MessageWriter<ButtonClickMessage>,
) {
    if event.button == PointerButton::Primary
        && let Ok(button) = slots.get(event.entity)
    {
        clicks.write(ButtonClickMessage {
            entity: event.entity,
            button: button.clone(),
        });
    }
}

fn build(commands: &mut Commands, parent: Entity) -> Parts {
    let mut child = |top, left, bottom, right| {
        commands
            .spawn((
                ChildOf(parent),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    top,
                    left,
                    bottom,
                    right,
                    ..default()
                },
            ))
            .id()
    };
    let parts = Parts {
        previous: Slot::default(),
        icon: child(percent(25), px(0), Val::Auto, px(0)),
        image: child(px(0), px(0), px(0), px(0)),
        count: child(Val::Auto, Val::Auto, px(4), px(7)),
        hint: child(px(3), px(7), Val::Auto, Val::Auto),
        bar: child(Val::Auto, px(0), px(0), px(0)),
    };
    commands.entity(parts.bar).insert(Node {
        position_type: PositionType::Absolute,
        bottom: px(0),
        width: percent(100),
        height: px(4),
        ..default()
    });
    commands
        .entity(parent)
        .insert(beuvy_runtime::focus::hidden_outline())
        .observe(click);
    parts
}

fn sync_slots(
    mut commands: Commands,
    theme: Res<ComponentTheme>,
    assets: Option<Res<AssetServer>>,
    fonts: Option<Res<beuvy_runtime::text::FontResource>>,
    mut slots: Query<
        (
            Entity,
            Option<Ref<ItemSlot>>,
            Option<Ref<SkillSlot>>,
            &mut Node,
            Ref<ComponentStyle>,
            Option<&mut Parts>,
        ),
        Or<(With<ItemSlot>, With<SkillSlot>)>,
    >,
) {
    for (entity, item, skill, mut node, style, mut existing) in &mut slots {
        let (slot, kind, changed) = match (&item, &skill) {
            (Some(item), _) => (&item.0, "item", item.is_changed()),
            (_, Some(skill)) => (&skill.0, "skill", skill.is_changed()),
            _ => continue,
        };
        let restyle = style.is_changed() || theme.is_changed();
        if !changed && !restyle {
            continue;
        }
        let fresh = existing.is_none();
        let mut new = fresh.then(|| build(&mut commands, entity));
        let parts = existing.as_deref_mut().or(new.as_mut()).unwrap();
        commands.entity(parts.bar).insert((
            slot.cooldown.unwrap_or(Cooldown::new(0., 1.)),
            if slot
                .cooldown
                .is_some_and(|c| c.remaining > 0. && c.duration > 0.)
            {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ));
        parts.previous.cooldown = slot.cooldown;
        if !fresh && !restyle && parts.previous == *slot {
            continue;
        }
        parts.previous.clone_from(slot);
        if let Some(width) = style.width {
            node.width = width;
        }
        if let Some(height) = style.height {
            node.height = height;
        }
        if node.width == Val::Auto {
            node.width = px(64);
        }
        if node.height == Val::Auto {
            node.height = px(64);
        }
        node.border = style
            .border
            .unwrap_or(UiRect::all(px(if slot.selected { 2 } else { 1 })));
        node.border_radius = style.radius.unwrap_or(BorderRadius::all(px(12)));
        node.overflow = Overflow::clip();
        let mut root = commands.entity(entity);
        root.insert((
            beuvy_runtime::focus::UiFocusable,
            Button {
                name: slot.action.clone(),
                ..default()
            },
            BackgroundColor(style.background.unwrap_or(if slot.disabled {
                theme.track
            } else {
                theme.surface
            })),
            BorderColor::all(style.border_color.unwrap_or(if slot.selected {
                theme.accent
            } else {
                theme.border
            })),
        ));
        if slot.disabled {
            root.insert(DisabledButton);
        } else {
            root.remove::<DisabledButton>();
        }
        if slot.drag_id.is_empty() {
            root.remove::<DragSource>();
        } else {
            root.insert(DragSource {
                id: slot.drag_id.clone(),
                kind: if slot.drag_kind.is_empty() {
                    kind.into()
                } else {
                    slot.drag_kind.clone()
                },
                disabled: slot.disabled,
            });
        }
        if slot.accepts.is_empty() {
            root.remove::<DropTarget>();
        } else {
            root.insert(DropTarget {
                accepts: slot.accepts.clone(),
                disabled: slot.disabled,
            });
        }
        let color = style.foreground.unwrap_or(if slot.disabled {
            theme.muted
        } else {
            theme.text
        });
        if let Some(server) = assets.as_ref().filter(|_| !slot.image.is_empty()) {
            commands.entity(parts.icon).insert(Visibility::Hidden);
            commands.entity(parts.image).insert((
                Visibility::Inherited,
                ImageNode {
                    color: if slot.disabled {
                        theme.muted
                    } else {
                        Color::WHITE
                    },
                    ..ImageNode::new(server.load(slot.image.clone()))
                },
            ));
        } else {
            commands.entity(parts.image).insert(Visibility::Hidden);
            commands.entity(parts.icon).insert((
                Visibility::Inherited,
                Text::new(&slot.icon),
                TextColor(color),
                beuvy_runtime::theme::component_font(fonts.as_deref(), 22.),
                TextLayout::justify(Justify::Center),
            ));
        }
        for (id, value) in [
            (
                parts.count,
                slot.count.map(|n| n.to_string()).unwrap_or_default(),
            ),
            (parts.hint, slot.key_hint.clone()),
        ] {
            commands.entity(id).insert((
                Text::new(value),
                TextColor(color),
                beuvy_runtime::theme::component_font(fonts.as_deref(), 12.),
            ));
        }
        if let Some(parts) = new {
            commands.entity(entity).insert(parts);
        }
    }
}

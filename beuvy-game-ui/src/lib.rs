mod anchor;
mod slots;
pub use anchor::WorldAnchor;
pub use slots::{ItemSlot, SkillSlot, Slot};

use beuvy_components::{Progress, ProgressPlugin, ProgressSet, ProgressTone};
use beuvy_declarative::{
    NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeUiAppExt, NativeUiComponent,
};
use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Progress, ProgressTone = ProgressTone::Success)]
pub struct StatusBar {
    pub current: f32,
    pub max: f32,
    pub shield: Option<f32>,
}

impl StatusBar {
    pub const fn new(current: f32, max: f32) -> Self {
        Self {
            current,
            max,
            shield: None,
        }
    }

    pub const fn with_shield(mut self, shield: f32) -> Self {
        self.shield = Some(shield);
        self
    }
}

#[derive(Component)]
pub struct StatusBarShield;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Progress, ProgressTone = ProgressTone::Warning)]
pub struct Cooldown {
    pub remaining: f32,
    pub duration: f32,
}

impl Cooldown {
    pub const fn new(remaining: f32, duration: f32) -> Self {
        Self {
            remaining,
            duration,
        }
    }
}

pub struct GameUiRuntimePlugin;

impl Plugin for GameUiRuntimePlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ProgressPlugin>() {
            app.add_plugins(ProgressPlugin);
        }
        slots::install(app);
        anchor::install(app);
        app.add_systems(PostUpdate, (sync_status, sync_cooldown).before(ProgressSet));
    }
}

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<GameUiRuntimePlugin>() {
            app.add_plugins(GameUiRuntimePlugin);
        }
        app.register_ui_component::<StatusBar>()
            .register_ui_component::<Cooldown>()
            .register_ui_component::<ItemSlot>()
            .register_ui_component::<SkillSlot>();
        slots::install_events(app);
    }
}

fn sync_cooldown(mut bars: Query<(&Cooldown, &mut Progress), Changed<Cooldown>>) {
    for (cooldown, mut progress) in &mut bars {
        *progress = Progress::new(cooldown.remaining, cooldown.duration);
    }
}

fn sync_status(
    mut commands: Commands,
    mut bars: Query<(Entity, &StatusBar, &mut Progress, Option<&Children>), Changed<StatusBar>>,
    mut shields: Query<&mut Node, With<StatusBarShield>>,
) {
    for (entity, status, mut progress, children) in &mut bars {
        *progress = Progress::new(status.current, status.max);
        let existing = children.and_then(|c| c.iter().find(|id| shields.contains(*id)));
        let Some(value) = status.shield else {
            if let Some(id) = existing {
                commands.entity(id).despawn();
            }
            continue;
        };
        let width = Val::Percent(Progress::new(value, status.max).fraction() * 100.0);
        if let Some(id) = existing {
            shields.get_mut(id).unwrap().width = width;
        } else {
            commands.entity(entity).with_child((
                StatusBarShield,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    width,
                    height: Val::Percent(35.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                ZIndex(1),
                BackgroundColor(Color::srgba(0.9, 0.98, 1.0, 0.8)),
                Pickable::IGNORE,
            ));
        }
    }
}

const fn number(name: &'static str, required: bool) -> NativeProp {
    NativeProp {
        name,
        kind: NativePropKind::Number,
        required,
        default: None,
    }
}

impl NativeUiComponent for StatusBar {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "StatusBar",
        slots: &[],
        events: &[],
        props: &[
            number("current", true),
            number("max", true),
            number("shield", false),
        ],
    };

    fn from_props(props: &NativeProps) -> Self {
        Self {
            current: props.number("current").unwrap_or_default() as f32,
            max: props.number("max").unwrap_or_default() as f32,
            shield: props.number("shield").map(|value| value as f32),
        }
    }
}

impl NativeUiComponent for Cooldown {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Cooldown",
        slots: &[],
        events: &[],
        props: &[number("remaining", true), number("duration", true)],
    };

    fn from_props(props: &NativeProps) -> Self {
        Self::new(
            props.number("remaining").unwrap_or_default() as f32,
            props.number("duration").unwrap_or_default() as f32,
        )
    }
}

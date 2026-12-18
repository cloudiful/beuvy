use beuvy_runtime::theme::ComponentTheme;
use bevy::prelude::*;
use bevy::ui::UiSystems;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Node = track(), BackgroundColor)]
pub struct Progress {
    pub value: f32,
    pub max: f32,
}

impl Progress {
    pub const fn new(value: f32, max: f32) -> Self {
        Self { value, max }
    }

    pub fn fraction(&self) -> f32 {
        if self.value.is_finite() && self.max.is_finite() && self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

impl Default for Progress {
    fn default() -> Self {
        Self::new(0.0, 1.0)
    }
}

fn track() -> Node {
    Node {
        width: Val::Px(160.0),
        height: Val::Px(12.0),
        ..default()
    }
}

#[derive(Component)]
pub struct ProgressFill;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProgressSet;

pub struct ProgressPlugin;

impl Plugin for ProgressPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ComponentTheme>().add_systems(
            PostUpdate,
            (sync_progress, color_progress)
                .chain()
                .in_set(ProgressSet)
                .before(UiSystems::Layout),
        );
    }
}

fn color_progress(
    theme: Res<ComponentTheme>,
    mut fills: Query<&mut BackgroundColor, With<ProgressFill>>,
    mut tracks: Query<&mut BackgroundColor, (With<Progress>, Without<ProgressFill>)>,
    mut previous: Local<Option<Color>>,
) {
    if theme.is_changed() {
        for mut fill in &mut fills {
            fill.0 = theme.success;
        }
        for mut track in &mut tracks {
            if Some(track.0) == *previous {
                track.0 = theme.track;
            }
        }
        *previous = Some(theme.track);
    }
}

fn sync_progress(
    theme: Res<ComponentTheme>,
    mut commands: Commands,
    mut bars: Query<
        (
            Entity,
            Ref<Progress>,
            &mut Node,
            &mut BackgroundColor,
            Option<&Children>,
        ),
        (Changed<Progress>, Without<ProgressFill>),
    >,
    mut fills: Query<&mut Node, With<ProgressFill>>,
) {
    for (entity, progress, mut node, mut background, children) in &mut bars {
        if progress.is_added() && background.0.alpha() == 0. {
            background.0 = theme.track;
        }
        if node.width == Val::Auto {
            node.width = track().width;
        }
        if node.height == Val::Auto {
            node.height = track().height;
        }
        let width = Val::Percent(progress.fraction() * 100.0);
        if let Some(fill) = children.and_then(|c| c.iter().find(|id| fills.contains(*id))) {
            fills.get_mut(fill).unwrap().width = width;
        } else {
            commands.entity(entity).with_child((
                ProgressFill,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    width,
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(theme.success),
                Pickable::IGNORE,
            ));
        }
    }
}

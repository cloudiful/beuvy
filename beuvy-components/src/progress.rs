use beuvy_runtime::theme::{ComponentStyle, ComponentTheme};
use bevy::prelude::*;
use bevy::ui::UiSystems;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Node = track(), BackgroundColor, ComponentStyle)]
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

#[derive(Component, Clone, Copy, Debug)]
pub enum ProgressTone {
    Primary,
    Success,
    Warning,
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
            sync_progress
                .in_set(ProgressSet)
                .before(beuvy_runtime::transition::TransitionSet)
                .before(UiSystems::Layout),
        );
    }
}

fn sync_progress(
    theme: Res<ComponentTheme>,
    mut commands: Commands,
    mut bars: Query<
        (
            Entity,
            Ref<Progress>,
            Ref<ComponentStyle>,
            Option<Ref<ProgressTone>>,
            &mut Node,
            &mut BackgroundColor,
            Option<&Children>,
        ),
        Without<ProgressFill>,
    >,
    mut fills: Query<(&mut Node, &mut BackgroundColor), With<ProgressFill>>,
) {
    for (entity, progress, style, tone, mut node, mut background, children) in &mut bars {
        let restyle = theme.is_changed()
            || style.is_changed()
            || progress.is_added()
            || tone.as_ref().is_some_and(|t| t.is_changed());
        if !restyle && !progress.is_changed() {
            continue;
        }
        if restyle {
            background.0 = style.background.unwrap_or(theme.track);
            node.border_radius = style.radius.unwrap_or(BorderRadius::MAX);
            if let Some(width) = style.width {
                node.width = width;
            }
            if let Some(height) = style.height {
                node.height = height;
            }
            if node.width == Val::Auto {
                node.width = track().width;
            }
            if node.height == Val::Auto {
                node.height = track().height;
            }
        }
        let color = style.foreground.unwrap_or(match tone.as_deref() {
            Some(ProgressTone::Success) => theme.success,
            Some(ProgressTone::Warning) => theme.warning,
            _ => theme.accent,
        });
        let width = Val::Percent(progress.fraction() * 100.0);
        if let Some(fill) = children.and_then(|c| c.iter().find(|id| fills.contains(*id))) {
            let (mut child, mut fill_color) = fills.get_mut(fill).unwrap();
            if child.width != width {
                child.width = width;
            }
            if restyle {
                fill_color.0 = color;
                child.border_radius = node.border_radius;
            }
        } else {
            commands.entity(entity).with_child((
                ProgressFill,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    width,
                    height: Val::Percent(100.0),
                    border_radius: node.border_radius,
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ));
        }
    }
}

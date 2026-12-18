use bevy::{ecs::query::QueryData, prelude::*, ui::UiSystems};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionEffect {
    Fade,
    Slide,
    Scale,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Node, Progress)]
pub struct Transition {
    pub show: bool,
    pub duration_ms: f32,
    pub effect: TransitionEffect,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            show: false,
            duration_ms: 200.0,
            effect: TransitionEffect::Fade,
        }
    }
}

#[derive(Component, Default)]
struct Progress {
    fraction: f32,
    hidden_display: Option<Display>,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TransitionSet;

pub struct TransitionPlugin;

impl Plugin for TransitionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Applied>()
            .add_systems(First, restore)
            .add_systems(
                PostUpdate,
                animate
                    .in_set(TransitionSet)
                    .before(crate::overlay::OverlaySet::Stack)
                    .before(UiSystems::Prepare),
            );
    }
}

#[derive(QueryData)]
#[query_data(mutable)]
struct Paint {
    background: Option<&'static mut BackgroundColor>,
    text: Option<&'static mut TextColor>,
    image: Option<&'static mut ImageNode>,
    border: Option<&'static mut BorderColor>,
    outline: Option<&'static mut Outline>,
}

impl PaintItem<'_, '_> {
    fn visit(&mut self, mut edit: impl FnMut(usize, &mut Color)) {
        if let Some(bg) = &mut self.background {
            edit(0, &mut bg.0);
        }
        if let Some(text) = &mut self.text {
            edit(1, &mut text.0);
        }
        if let Some(image) = &mut self.image {
            edit(2, &mut image.color);
        }
        if let Some(border) = &mut self.border {
            edit(3, &mut border.top);
            edit(4, &mut border.right);
            edit(5, &mut border.bottom);
            edit(6, &mut border.left);
        }
        if let Some(outline) = &mut self.outline {
            edit(7, &mut outline.color);
        }
    }
}

#[derive(Resource, Default)]
struct Applied {
    transforms: Vec<(Entity, UiTransform, UiTransform)>,
    colors: Vec<(Entity, [Option<(f32, f32)>; 8])>,
}

fn restore(
    mut applied: ResMut<Applied>,
    mut transforms: Query<&mut UiTransform>,
    mut paints: Query<Paint>,
) {
    for (entity, original, animated) in applied.transforms.drain(..) {
        if let Ok(mut transform) = transforms.get_mut(entity)
            && *transform == animated
        {
            *transform = original;
        }
    }
    for (entity, alphas) in applied.colors.drain(..).rev() {
        if let Ok(mut paint) = paints.get_mut(entity) {
            paint.visit(|index, color| {
                if let Some((original, animated)) = alphas[index]
                    && color.alpha() == animated
                {
                    color.set_alpha(original);
                }
            });
        }
    }
}

fn animate(
    mut commands: Commands,
    time: Res<Time>,
    mut roots: Query<(
        Entity,
        Option<&Transition>,
        &mut Progress,
        &mut Node,
        &mut UiTransform,
    )>,
    children: Query<&Children>,
    mut paints: Query<Paint>,
    mut applied: ResMut<Applied>,
) {
    for (entity, transition, mut progress, mut node, mut transform) in &mut roots {
        let Some(transition) = transition else {
            if let Some(display) = progress.hidden_display
                && node.display == Display::None
            {
                node.display = display;
            }
            commands.entity(entity).remove::<Progress>();
            continue;
        };
        let step = if transition.duration_ms > 0.0 {
            time.delta_secs() * 1000.0 / transition.duration_ms
        } else {
            1.0
        };
        let fraction =
            (progress.fraction + if transition.show { step } else { -step }).clamp(0.0, 1.0);
        progress.fraction = fraction;
        if !transition.show && fraction == 0.0 {
            if node.display != Display::None {
                progress.hidden_display = Some(node.display);
                node.display = Display::None;
            }
            continue;
        }
        if let Some(display) = progress.hidden_display.take()
            && node.display == Display::None
        {
            node.display = display;
        }
        if fraction == 1.0 {
            continue;
        }
        let original = *transform;
        match transition.effect {
            TransitionEffect::Fade => {
                for target in std::iter::once(entity).chain(children.iter_descendants(entity)) {
                    if let Ok(mut paint) = paints.get_mut(target) {
                        let mut alphas = [None; 8];
                        paint.visit(|index, color| {
                            let alpha = color.alpha();
                            color.set_alpha(alpha * fraction);
                            alphas[index] = Some((alpha, color.alpha()));
                        });
                        applied.colors.push((target, alphas));
                    }
                }
                continue;
            }
            TransitionEffect::Scale => transform.scale *= 0.9 + 0.1 * fraction,
            TransitionEffect::Slide => {
                let offset = 16.0 * (1.0 - fraction);
                transform.translation.y = match original.translation.y {
                    Val::Px(y) => Val::Px(y + offset),
                    Val::Percent(y) => Val::Percent(y + offset),
                    Val::Vw(y) => Val::Vw(y + offset / 16.0),
                    Val::Vh(y) => Val::Vh(y + offset / 16.0),
                    Val::VMin(y) => Val::VMin(y + offset / 16.0),
                    Val::VMax(y) => Val::VMax(y + offset / 16.0),
                    Val::Em(y) => Val::Em(y + offset / 16.0),
                    Val::Rem(y) => Val::Rem(y + offset / 16.0),
                    Val::Auto => Val::Px(offset),
                };
            }
        }
        applied.transforms.push((entity, original, *transform));
    }
}

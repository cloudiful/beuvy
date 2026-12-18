use crate::button::{Button, ButtonClickMessage, DisabledButton};
use crate::focus::{UiFocusable, UiFocused};
use crate::input::{DisabledInput, InputField};
use crate::interaction_style::UiDisabled;
use crate::link::{DisabledLink, Link};
use crate::overlay::{OverlaySet, OverlayStack};
use bevy::ecs::system::SystemParam;
use bevy::input_focus::{
    FocusCause, InputFocus,
    directional_navigation::{DirectionalNavigationMap, FocusableArea, NavNeighbor},
    navigator::find_best_candidate,
};
use bevy::math::CompassOctant;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Component, Clone, Copy, Debug)]
pub struct FocusScope {
    pub autofocus: bool,
    pub wrap: bool,
}

impl Default for FocusScope {
    fn default() -> Self {
        Self {
            autofocus: false,
            wrap: true,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct DefaultFocus;

#[derive(Message, Clone, Copy, Debug)]
pub struct NavigationActivate(pub Entity);

#[derive(Default)]
pub struct NavigationPlugin;

impl Plugin for NavigationPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::overlay::OverlayPlugin>() {
            app.add_plugins(crate::overlay::OverlayPlugin);
        }
        app.init_resource::<InputFocus>()
            .add_systems(PostUpdate, focus_clicked_button.before(OverlaySet::Stack))
            .add_message::<ButtonClickMessage>()
            .add_message::<NavigationActivate>()
            .add_systems(
                PreUpdate,
                navigate
                    .after(bevy::input::InputSystems)
                    .before(OverlaySet::Dismiss),
            )
            .add_systems(
                PostUpdate,
                (repair, sync_buttons)
                    .chain()
                    .after(OverlaySet::Stack)
                    .before(bevy::input_focus::InputFocusSystems::FocusChangeEvents),
            );
    }
}

#[derive(SystemParam)]
struct Tree<'w, 's> {
    stack: Res<'w, OverlayStack>,
    scopes: Query<'w, 's, (Entity, &'static FocusScope)>,
    parents: Query<'w, 's, &'static ChildOf>,
    children: Query<'w, 's, &'static Children>,
    nodes: Query<'w, 's, (Option<&'static Node>, Option<&'static Visibility>)>,
    disabled: Query<
        'w,
        's,
        (),
        Or<(
            With<UiDisabled>,
            With<DisabledButton>,
            With<DisabledInput>,
            With<DisabledLink>,
        )>,
    >,
    controls: Query<'w, 's, (), Or<(With<Button>, With<UiFocusable>)>>,
    inputs: Query<'w, 's, (), With<InputField>>,
    defaults: Query<'w, 's, (), With<DefaultFocus>>,
    windows: Query<'w, 's, (), With<PrimaryWindow>>,
}

struct Targets {
    root: Entity,
    items: Vec<Entity>,
    initial: Entity,
    wrap: bool,
}

impl Tree<'_, '_> {
    fn available(&self, entity: Entity) -> bool {
        self.nodes.get(entity).is_ok_and(|(node, visibility)| {
            !node.is_some_and(|node| node.display == Display::None)
                && visibility != Some(&Visibility::Hidden)
                && !self.disabled.contains(entity)
        })
    }

    fn targets(&self, root: Entity) -> Option<Targets> {
        if self
            .parents
            .iter_ancestors(root)
            .any(|e| !self.available(e))
        {
            return None;
        }
        let mut pending = vec![root];
        let mut items = Vec::new();
        while let Some(entity) = pending.pop() {
            if !self.available(entity) {
                continue;
            }
            if self.controls.contains(entity) {
                items.push(entity);
            }
            if let Ok(children) = self.children.get(entity) {
                pending.extend(children.iter().rev());
            }
        }
        let initial = items
            .iter()
            .copied()
            .find(|&e| self.defaults.contains(e))
            .unwrap_or(*items.first()?);
        Some(Targets {
            root,
            items,
            initial,
            wrap: self.scopes.get(root).map_or(true, |(_, scope)| scope.wrap),
        })
    }

    fn root(&self, entity: Entity) -> Option<Entity> {
        std::iter::once(entity)
            .chain(self.parents.iter_ancestors(entity))
            .find(|&e| self.scopes.contains(e))
    }

    fn select(&self, current: Option<Entity>, moving: bool) -> Option<Targets> {
        if let Some(top) = self.stack.top() {
            return self.targets(top);
        }
        if let Some(entity) = current.filter(|&e| !self.windows.contains(e)) {
            if !self.controls.contains(entity) {
                return None;
            }
            return self.targets(self.root(entity)?);
        }
        let mut roots: Vec<_> = self
            .scopes
            .iter()
            .filter(|(_, s)| moving || s.autofocus)
            .map(|(e, _)| e)
            .collect();
        roots.sort_unstable_by_key(|e| e.index());
        roots.into_iter().find_map(|e| self.targets(e))
    }
}

fn focus_clicked_button(
    tree: Tree,
    mut clicks: MessageReader<PointerClick>,
    buttons: Query<(), (Or<(With<Button>, With<UiFocusable>)>, Without<InputField>)>,
    mut focus: ResMut<InputFocus>,
) {
    for click in clicks
        .read()
        .filter(|click| click.button == PointerButton::Primary)
    {
        let Some(id) = std::iter::once(click.entity)
            .chain(tree.parents.iter_ancestors(click.entity))
            .find(|id| buttons.contains(*id))
        else {
            continue;
        };
        let Some(scope) = tree.stack.top().or_else(|| tree.root(id)) else {
            continue;
        };
        if tree
            .targets(scope)
            .is_some_and(|targets| targets.items.contains(&id))
        {
            focus.set(id, FocusCause::Pressed);
        }
    }
}

#[derive(Default)]
struct StickRepeat {
    held: Option<CompassOctant>,
    delay: f32,
}

impl StickRepeat {
    fn step(&mut self, stick: Vec2, dt: f32) -> Option<CompassOctant> {
        let threshold = if self.held.is_some() { 0.4 } else { 0.6 };
        if stick.abs().max_element() < threshold {
            self.held = None;
            return None;
        }
        let direction = if stick.x.abs() > stick.y.abs() {
            if stick.x > 0. {
                CompassOctant::East
            } else {
                CompassOctant::West
            }
        } else if stick.y > 0. {
            CompassOctant::North
        } else {
            CompassOctant::South
        };
        if self.held != Some(direction) {
            self.held = Some(direction);
            self.delay = 0.38;
        } else {
            self.delay -= dt;
            if self.delay > 0. {
                return None;
            }
            self.delay = 0.1;
        }
        Some(direction)
    }
}

#[derive(SystemParam)]
struct NavigationInput<'w, 's> {
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    pads: Query<'w, 's, &'static Gamepad>,
    time: Option<Res<'w, Time<Real>>>,
    repeat: Local<'s, StickRepeat>,
    map: Option<Res<'w, DirectionalNavigationMap>>,
}

fn navigate(
    tree: Tree,
    mut focus: ResMut<InputFocus>,
    input: NavigationInput,
    geometry: Query<(&UiGlobalTransform, &ComputedNode)>,
    buttons: Query<&Button, (Without<InputField>, Without<Link>)>,
    mut clicks: MessageWriter<ButtonClickMessage>,
    mut activated: MessageWriter<NavigationActivate>,
) {
    let NavigationInput {
        keys,
        pads,
        time,
        mut repeat,
        map,
    } = input;
    let stick = pads
        .iter()
        .map(Gamepad::left_stick)
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or_default();
    let analog = repeat.step(stick, time.as_ref().map_or(0., |time| time.delta_secs()));
    let key = |k| keys.as_ref().is_some_and(|keys| keys.just_pressed(k));
    let pad = |b| pads.iter().any(|pad| pad.just_pressed(b));
    let tab = key(KeyCode::Tab);
    let direction = [
        (
            KeyCode::ArrowUp,
            GamepadButton::DPadUp,
            CompassOctant::North,
        ),
        (
            KeyCode::ArrowDown,
            GamepadButton::DPadDown,
            CompassOctant::South,
        ),
        (
            KeyCode::ArrowLeft,
            GamepadButton::DPadLeft,
            CompassOctant::West,
        ),
        (
            KeyCode::ArrowRight,
            GamepadButton::DPadRight,
            CompassOctant::East,
        ),
    ]
    .into_iter()
    .find_map(|(k, b, d)| (key(k) || pad(b)).then_some(d))
    .or(analog);
    let moving = tab || direction.is_some();
    let activate = key(KeyCode::Enter)
        || key(KeyCode::NumpadEnter)
        || key(KeyCode::Space)
        || pad(GamepadButton::South);
    if !moving && !activate {
        return;
    }
    let current = focus.get();
    let Some(targets) = tree.select(current, moving) else {
        return;
    };
    let items = &targets.items;
    let reverse = tab
        && keys
            .as_ref()
            .is_some_and(|keys| keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
    let Some(index) = items.iter().position(|&e| Some(e) == current) else {
        if moving {
            focus.set(
                if reverse {
                    items[items.len() - 1]
                } else {
                    targets.initial
                },
                FocusCause::Navigated,
            );
        }
        return;
    };
    let entity = items[index];
    if !tab
        && tree.inputs.contains(entity)
        && keys.as_ref().is_some_and(|keys| {
            keys.any_just_pressed([
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
                KeyCode::ArrowUp,
                KeyCode::ArrowDown,
            ])
        })
    {
        return;
    }
    if !moving {
        if !tree.inputs.contains(entity) {
            activated.write(NavigationActivate(entity));
        }
        if let Ok(button) = buttons.get(entity) {
            clicks.write(ButtonClickMessage {
                entity,
                button: button.clone(),
            });
        }
        return;
    }
    let mut backward = reverse;
    if let Some(direction) = direction.filter(|_| !tab) {
        if let Some(map) = map {
            match map.get_neighbor(entity, direction) {
                NavNeighbor::Blocked => return,
                NavNeighbor::Set(next) if items.contains(&next) => {
                    focus.set(next, FocusCause::Navigated);
                    return;
                }
                _ => {}
            }
        }
        let areas: Vec<_> = items
            .iter()
            .filter_map(|&entity| {
                let (transform, node) = geometry.get(entity).ok()?;
                Some(FocusableArea {
                    entity,
                    position: transform.to_scale_angle_translation().2,
                    size: node.size(),
                })
            })
            .collect();
        if let Some(origin) = areas.iter().find(|a| a.entity == entity)
            && areas.iter().any(|a| a.position != origin.position)
        {
            if let Some(next) = find_best_candidate(origin, direction, &areas, &default()) {
                focus.set(next, FocusCause::Navigated);
            }
            return;
        }
        backward = matches!(direction, CompassOctant::West | CompassOctant::North);
    }
    let next = if backward {
        index.checked_sub(1)
    } else {
        Some(index + 1)
    };
    let next = next.and_then(|i| items.get(i)).copied().or_else(|| {
        targets
            .wrap
            .then(|| items[if backward { items.len() - 1 } else { 0 }])
    });
    if let Some(next) = next {
        focus.set(next, FocusCause::Navigated);
    }
}

fn repair(
    tree: Tree,
    mut focus: ResMut<InputFocus>,
    mut previous: Local<Option<(Entity, Entity)>>,
) {
    let current = focus.get();
    let old = previous.take();
    let removed = old.filter(|&(e, _)| {
        (!tree.nodes.contains(e) && current.is_none())
            || (current == Some(e) && !tree.controls.contains(e))
    });
    if let Some(entity) = current
        && tree.controls.contains(entity)
        && let Some(root) = tree.stack.top().or_else(|| tree.root(entity))
        && (entity == root || tree.parents.iter_ancestors(entity).any(|e| e == root))
        && tree.available(entity)
        && tree
            .parents
            .iter_ancestors(entity)
            .all(|e| tree.available(e))
    {
        *previous = Some((entity, root));
        return;
    }
    let targets = if tree.stack.top().is_none()
        && let Some((_, root)) = removed
    {
        tree.scopes
            .contains(root)
            .then(|| tree.targets(root))
            .flatten()
    } else {
        tree.select(current, false)
    };
    if let Some(targets) = targets {
        let entity = current
            .filter(|e| targets.items.contains(e))
            .unwrap_or(targets.initial);
        if current != Some(entity) {
            focus.set(entity, FocusCause::Navigated);
        }
        *previous = Some((entity, targets.root));
    } else if current.is_some()
        && (tree.stack.top().is_some()
            || removed.is_some()
            || current.is_some_and(|e| tree.root(e).is_some() && tree.controls.contains(e)))
    {
        focus.clear();
    }
}

fn sync_buttons(
    mut commands: Commands,
    focus: Res<InputFocus>,
    mut previous: Local<Option<Entity>>,
    buttons: Query<Has<UiFocused>, (Or<(With<Button>, With<UiFocusable>)>, Without<InputField>)>,
) {
    if !focus.is_changed() && *previous == focus.get() {
        return;
    }
    let last = *previous;
    *previous = focus.get();
    for entity in last.into_iter().chain(focus.get()) {
        let Ok(marked) = buttons.get(entity) else {
            continue;
        };
        let selected = focus.get() == Some(entity);
        if selected && !marked {
            commands.entity(entity).try_insert(UiFocused);
        }
        if !selected && marked {
            commands.entity(entity).try_remove::<UiFocused>();
        }
    }
}

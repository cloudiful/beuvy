use crate::popup::PopupPanel;
use bevy::{
    input::InputSystems,
    input_focus::{FocusCause, InputFocus},
    picking::PickingSystems,
    prelude::*,
    ui::UiSystems,
};

#[derive(Component, Clone, Copy, Debug)]
#[require(Node)]
pub struct Overlay {
    pub open: bool,
    pub dismiss_on_escape: bool,
    pub dismiss_on_outside: bool,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            open: false,
            dismiss_on_escape: true,
            dismiss_on_outside: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayDismissReason {
    Escape,
    GamepadBack,
    Outside,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct OverlayDismiss {
    pub entity: Entity,
    pub reason: OverlayDismissReason,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlaySet {
    Stack,
    Dismiss,
}

struct Entry {
    entity: Entity,
    restore: Option<Entity>,
}

#[derive(Resource, Default)]
pub struct OverlayStack {
    entries: Vec<Entry>,
    shield: Option<Entity>,
    popup: Option<Entity>,
    cancel: Option<Entity>,
}

impl OverlayStack {
    pub fn top(&self) -> Option<Entity> {
        self.entries.last().map(|entry| entry.entity)
    }
    pub fn depth(&self) -> usize {
        self.entries.len()
    }
    pub fn tooltip_layer(&self) -> i32 {
        if self.entries.is_empty() {
            900
        } else {
            layer(self.depth() - 1) + 2
        }
    }
    pub fn popup_cancel_target(&self) -> Option<Entity> {
        self.cancel
    }
    pub fn allows_popup_dismiss(&self, panel: Entity) -> bool {
        if let Some(target) = self.cancel {
            return target == panel;
        }
        self.popup == Some(panel)
    }
}

#[derive(Component)]
struct Closed(Display);

#[derive(Component)]
pub struct DismissiblePopup;

#[derive(Component)]
struct RaisedPopup(i32);

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OverlayStack>()
            .init_resource::<InputFocus>()
            .add_message::<PointerClick>()
            .add_message::<OverlayDismiss>()
            .add_systems(
                PreUpdate,
                dismiss
                    .in_set(OverlaySet::Dismiss)
                    .after(InputSystems)
                    .after(PickingSystems::Last),
            )
            .add_systems(
                PostUpdate,
                (sync_display, sync_stack, sync_popups)
                    .chain()
                    .in_set(OverlaySet::Stack)
                    .before(UiSystems::Prepare),
            );
    }
}

fn sync_display(
    mut commands: Commands,
    mut panels: Query<(Entity, &Overlay, &mut Node, Option<&Closed>)>,
    mut removed: RemovedComponents<Overlay>,
    mut detached: Query<(&mut Node, Option<&Closed>), Without<Overlay>>,
) {
    for id in removed.read() {
        if let Ok((mut node, closed)) = detached.get_mut(id) {
            if let Some(closed) = closed {
                node.display = closed.0;
            }
            commands.entity(id).remove::<(Closed, GlobalZIndex)>();
        }
    }
    for (id, overlay, mut node, closed) in &mut panels {
        if !overlay.open {
            if closed.is_none() {
                commands.entity(id).insert(Closed(node.display));
            }
            if node.display != Display::None {
                node.display = Display::None;
            }
        } else if let Some(closed) = closed {
            node.display = closed.0;
            commands.entity(id).remove::<Closed>();
        }
    }
}

fn visible(
    entity: Entity,
    parents: &Query<&ChildOf>,
    nodes: &Query<(Option<&Node>, Option<&Visibility>)>,
) -> bool {
    std::iter::once(entity)
        .chain(parents.iter_ancestors(entity))
        .all(|id| {
            nodes.get(id).is_ok_and(|(node, visibility)| {
                node.is_none_or(|n| n.display != Display::None)
                    && visibility != Some(&Visibility::Hidden)
            })
        })
}

fn layer(index: usize) -> i32 {
    1000 + index as i32 * 3
}

fn sync_stack(
    mut commands: Commands,
    mut stack: ResMut<OverlayStack>,
    mut focus: ResMut<InputFocus>,
    panels: Query<(Entity, &Overlay, Option<&GlobalZIndex>)>,
    parents: Query<&ChildOf>,
    nodes: Query<(Option<&Node>, Option<&Visibility>)>,
    cameras: Query<&UiTargetCamera>,
) {
    if panels.is_empty() && stack.entries.is_empty() {
        return;
    }
    let previous = (stack.top(), stack.depth());
    let mut active = Vec::new();
    for (id, panel, z) in &panels {
        if panel.open && visible(id, &parents, &nodes) {
            active.push(id);
        } else if z.is_some() {
            commands.entity(id).remove::<GlobalZIndex>();
        }
    }
    for i in (0..stack.entries.len()).rev() {
        if active.contains(&stack.entries[i].entity) {
            continue;
        }
        let removed = stack.entries.remove(i);
        if let Some(next) = stack.entries.get_mut(i) {
            next.restore = removed.restore;
        } else if let Some(id) = removed.restore.filter(|id| visible(*id, &parents, &nodes)) {
            focus.set(id, FocusCause::Navigated);
        } else if focus.get().is_some() {
            focus.clear();
        }
    }
    active.sort_by_key(|&id| (parents.iter_ancestors(id).count(), id.index()));
    for id in active {
        if !stack.entries.iter().any(|entry| entry.entity == id) {
            stack.entries.push(Entry {
                entity: id,
                restore: focus.get(),
            });
            if focus.get().is_some() {
                focus.clear();
            }
        }
    }
    for (index, entry) in stack.entries.iter().enumerate() {
        let z = layer(index);
        if panels
            .get(entry.entity)
            .unwrap()
            .2
            .is_none_or(|current| current.0 != z)
        {
            commands.entity(entry.entity).insert(GlobalZIndex(z));
        }
    }
    if previous != (stack.top(), stack.depth())
        || (!stack.entries.is_empty() && stack.shield.is_none())
    {
        if let Some(shield) = stack.shield.take() {
            commands.entity(shield).try_despawn();
        }
        if let Some(top) = stack.top() {
            let mut shield = commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                GlobalZIndex(layer(stack.depth() - 1) - 1),
                BackgroundColor(Color::srgba(0., 0., 0., 0.38)),
                Pickable::default(),
            ));
            if let Some(camera) = std::iter::once(top)
                .chain(parents.iter_ancestors(top))
                .find_map(|id| cameras.get(id).ok())
            {
                shield.insert(UiTargetCamera(camera.entity()));
            }
            stack.shield = Some(shield.id());
        }
    }
}

fn sync_popups(
    mut commands: Commands,
    mut stack: ResMut<OverlayStack>,
    parents: Query<&ChildOf>,
    nodes: Query<(Option<&Node>, Option<&Visibility>)>,
    mut panels: Query<
        (Entity, &PopupPanel, &mut GlobalZIndex, Option<&RaisedPopup>),
        With<DismissiblePopup>,
    >,
) {
    let mut best = None;
    for (id, panel, mut z, raised) in &mut panels {
        let inside = stack
            .top()
            .is_some_and(|top| parents.iter_ancestors(panel.anchor()).any(|p| p == top));
        if inside {
            if raised.is_none() {
                commands.entity(id).insert(RaisedPopup(z.0));
            }
            let target = layer(stack.depth() - 1) + 1;
            if z.0 != target {
                z.0 = target;
            }
        } else if let Some(original) = raised {
            z.0 = original.0;
            commands.entity(id).remove::<RaisedPopup>();
        }
        if (inside || stack.top().is_none())
            && visible(id, &parents, &nodes)
            && visible(panel.anchor(), &parents, &nodes)
        {
            best = best.max(Some((z.0, id)));
        }
    }
    stack.popup = best.map(|(_, id)| id);
}

fn dismiss(
    mut stack: ResMut<OverlayStack>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    pads: Query<&Gamepad>,
    mut clicks: MessageReader<PointerClick>,
    panels: Query<&Overlay>,
    drag: Option<Res<crate::drag::DragState>>,
    mut requests: MessageWriter<OverlayDismiss>,
) {
    stack.cancel = None;
    let shield = stack.shield;
    let outside = clicks.read().last().is_some_and(|click| {
        click.button == PointerButton::Primary && Some(click.entity) == shield
    });
    if drag.is_some_and(|state| state.dragging()) {
        return;
    }
    let reason = if keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        OverlayDismissReason::Escape
    } else if pads.iter().any(|pad| pad.just_pressed(GamepadButton::East)) {
        OverlayDismissReason::GamepadBack
    } else if outside {
        OverlayDismissReason::Outside
    } else {
        return;
    };
    if let Some(popup) = stack.popup {
        if reason != OverlayDismissReason::Outside {
            stack.cancel = Some(popup);
        }
        return;
    }
    let Some(entity) = stack.top() else { return };
    let Ok(panel) = panels.get(entity) else {
        return;
    };
    let allowed = match reason {
        OverlayDismissReason::Outside => panel.dismiss_on_outside,
        _ => panel.dismiss_on_escape,
    };
    if panel.open && allowed {
        requests.write(OverlayDismiss { entity, reason });
    }
}

use bevy::{
    picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput},
    prelude::*,
    ui::UiScale,
};

#[derive(Component, Clone, Debug)]
#[require(Node)]
pub struct DragSource {
    pub id: String,
    pub kind: String,
    pub disabled: bool,
}

#[derive(Component, Clone, Debug)]
#[require(Node)]
pub struct DropTarget {
    pub accepts: String,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragPayload {
    pub id: String,
    pub kind: String,
}

#[derive(Message, Debug, Clone)]
pub struct DropAccepted {
    pub source: Entity,
    pub target: Entity,
    pub payload: DragPayload,
}

#[derive(Message, Debug, Clone)]
pub struct DragCancelled {
    pub source: Entity,
    pub payload: DragPayload,
}

#[derive(Component)]
pub struct DragPreview;

struct Active {
    source: Entity,
    picked: Entity,
    pointer: PointerId,
    preview: Entity,
    payload: DragPayload,
}

impl Active {
    fn valid(&self, sources: &Query<&DragSource>) -> bool {
        sources
            .get(self.source)
            .is_ok_and(|s| !s.disabled && s.id == self.payload.id && s.kind == self.payload.kind)
    }
}

#[derive(Resource, Default)]
pub struct DragState(Option<Active>);

impl DragState {
    pub fn dragging(&self) -> bool {
        self.0.is_some()
    }

    fn cancel(&mut self, commands: &mut Commands, events: &mut MessageWriter<DragCancelled>) {
        if let Some(active) = self.0.take() {
            commands.entity(active.preview).try_despawn();
            events.write(DragCancelled {
                source: active.source,
                payload: active.payload,
            });
        }
    }
}

pub struct DragPlugin;

impl Plugin for DragPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DragState>()
            .init_resource::<UiScale>()
            .add_message::<PointerInput>()
            .add_message::<DropAccepted>()
            .add_message::<DragCancelled>()
            .add_observer(start)
            .add_observer(move_preview)
            .add_observer(accept)
            .add_observer(end)
            .add_observer(cancel_pointer)
            .add_systems(
                PreUpdate,
                check_cancel.after(crate::overlay::OverlaySet::Dismiss),
            );
    }
}

fn position(node: &mut Node, point: Vec2, scale: &UiScale) {
    let point = point / scale.0 + Vec2::splat(12.0);
    node.left = px(point.x);
    node.top = px(point.y);
}

fn start(
    event: On<PointerDragStart>,
    parents: Query<&ChildOf>,
    sources: Query<&DragSource>,
    mut state: ResMut<DragState>,
    scale: Res<UiScale>,
    fonts: Option<Res<crate::text::FontResource>>,
    mut commands: Commands,
) {
    if state.dragging()
        || event.button != PointerButton::Primary
        || event.entity != event.original_event_target()
    {
        return;
    }
    let Some((entity, source)) = std::iter::once(event.entity)
        .chain(parents.iter_ancestors(event.entity))
        .find_map(|e| sources.get(e).ok().map(|s| (e, s)))
    else {
        return;
    };
    if source.disabled {
        return;
    }
    let mut node = Node {
        position_type: PositionType::Absolute,
        padding: UiRect::axes(px(8), px(4)),
        ..default()
    };
    position(&mut node, event.pointer.position, &scale);
    let preview = commands
        .spawn((
            DragPreview,
            node,
            Text::new(source.id.clone()),
            crate::theme::component_font(fonts.as_deref(), 15.),
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 0.9)),
            GlobalZIndex(i32::MAX),
            Pickable::IGNORE,
        ))
        .id();
    state.0 = Some(Active {
        source: entity,
        picked: event.original_event_target(),
        pointer: event.pointer.id,
        preview,
        payload: DragPayload {
            id: source.id.clone(),
            kind: source.kind.clone(),
        },
    });
}

fn move_preview(
    event: On<PointerDrag>,
    state: Res<DragState>,
    scale: Res<UiScale>,
    mut previews: Query<&mut Node, With<DragPreview>>,
) {
    if let Some(active) = &state.0
        && active.pointer == event.pointer.id
        && active.picked == event.entity
        && event.button == PointerButton::Primary
        && let Ok(mut node) = previews.get_mut(active.preview)
    {
        position(&mut node, event.pointer.position, &scale);
    }
}

fn accept(
    event: On<PointerDragDrop>,
    parents: Query<&ChildOf>,
    mut state: ResMut<DragState>,
    sources: Query<&DragSource>,
    targets: Query<&DropTarget>,
    mut commands: Commands,
    mut events: MessageWriter<DropAccepted>,
) {
    let Some(active) = &state.0 else { return };
    if event.button != PointerButton::Primary
        || event.entity != event.original_event_target()
        || active.pointer != event.pointer.id
        || active.picked != event.dropped
    {
        return;
    }
    let Some((entity, target)) = std::iter::once(event.entity)
        .chain(parents.iter_ancestors(event.entity))
        .find_map(|e| targets.get(e).ok().map(|t| (e, t)))
    else {
        return;
    };
    if target.disabled || target.accepts != active.payload.kind || !active.valid(&sources) {
        return;
    }
    let active = state.0.take().unwrap();
    commands.entity(active.preview).try_despawn();
    events.write(DropAccepted {
        source: active.source,
        target: entity,
        payload: active.payload,
    });
}

fn end(
    event: On<PointerDragEnd>,
    mut state: ResMut<DragState>,
    mut commands: Commands,
    mut events: MessageWriter<DragCancelled>,
) {
    if let Some(active) = &state.0
        && active.pointer == event.pointer.id
        && active.picked == event.entity
        && event.button == PointerButton::Primary
    {
        state.cancel(&mut commands, &mut events);
    }
}

fn cancel_pointer(
    event: On<PointerCancel>,
    mut state: ResMut<DragState>,
    mut commands: Commands,
    mut events: MessageWriter<DragCancelled>,
) {
    if state
        .0
        .as_ref()
        .is_some_and(|a| a.pointer == event.pointer.id)
    {
        state.cancel(&mut commands, &mut events);
    }
}

fn check_cancel(
    mut state: ResMut<DragState>,
    sources: Query<&DragSource>,
    entities: Query<()>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    pads: Query<&Gamepad>,
    mut input: MessageReader<PointerInput>,
    mut commands: Commands,
    mut events: MessageWriter<DragCancelled>,
) {
    let cancelled = input.read().any(|e| {
        matches!(e.action, PointerAction::Cancel)
            && state.0.as_ref().is_some_and(|a| a.pointer == e.pointer_id)
    });
    input.clear();
    if let Some(active) = &state.0
        && (cancelled
            || !active.valid(&sources)
            || !entities.contains(active.picked)
            || pads.iter().any(|pad| pad.just_pressed(GamepadButton::East))
            || keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)))
    {
        state.cancel(&mut commands, &mut events);
    }
}

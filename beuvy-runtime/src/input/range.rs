use super::range_geometry::{
    RANGE_TRACK_HEIGHT, RANGE_TRACK_WIDTH, centered_thumb_top, computed_node_logical_height,
    computed_node_logical_width, range_thumb_size, range_track_inset, range_value_from_pointer,
    snap_slider_pixel,
};
use super::value::{format_numeric_value, range_progress, snap_numeric_value};
use super::{
    DisabledInput, InputField, InputValueChangedMessage, RangeFill, RangeState, RangeThumb,
    RangeTrack, push_range_value_changed,
};
use bevy::picking::Pickable;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform, Val::Px};

const RANGE_FILL_PADDING_Y: f32 = 3.0;

fn range_fill_inset_y() -> f32 {
    range_track_inset() + RANGE_FILL_PADDING_Y
}

fn slider_theme() -> &'static crate::style::UiThemeConfig {
    crate::style::ui_theme()
}

pub(crate) fn spawn_range_track(world: &mut World, input: Entity) -> Entity {
    let slider = &slider_theme().control.slider;
    let mut node = Node {
        min_width: Px(120.0),
        max_width: Px(RANGE_TRACK_WIDTH),
        height: Px(RANGE_TRACK_HEIGHT),
        flex_grow: 1.0,
        overflow: Overflow::clip(),
        ..default()
    };
    node.border = UiRect::all(Px(range_track_inset()));
    node.border_radius = BorderRadius::MAX;
    world
        .spawn((
            RangeTrack { input },
            node,
            BorderColor::all(slider.track.border.to_bevy()),
            BackgroundColor(slider.track.background.to_bevy()),
            Visibility::Visible,
        ))
        .observe(range_track_press)
        .observe(range_track_drag_start)
        .observe(range_track_drag)
        .observe(range_track_drag_end)
        .id()
}

pub(crate) fn spawn_range_fill(world: &mut World) -> Entity {
    let slider = &slider_theme().control.slider;
    world
        .spawn((
            RangeFill,
            Pickable::IGNORE,
            {
                let mut node = Node {
                    position_type: PositionType::Absolute,
                    left: Px(range_track_inset()),
                    top: Px(range_fill_inset_y()),
                    bottom: Px(range_fill_inset_y()),
                    width: Px(0.0),
                    ..default()
                };
                node.border_radius = BorderRadius::MAX;
                node
            },
            BackgroundColor(slider.fill_background.to_bevy()),
        ))
        .id()
}

pub(crate) fn spawn_range_thumb(world: &mut World) -> Entity {
    let slider = &slider_theme().control.slider;
    let size = range_thumb_size();
    world
        .spawn((
            RangeThumb,
            Pickable::IGNORE,
            {
                let mut node = Node {
                    position_type: PositionType::Absolute,
                    left: Px(range_track_inset()),
                    top: Px(centered_thumb_top(RANGE_TRACK_HEIGHT, size)),
                    width: Px(size),
                    height: Px(size),
                    ..default()
                };
                node.border_radius = BorderRadius::MAX;
                node
            },
            BorderColor::all(slider.thumb_border.to_bevy()),
            BackgroundColor(slider.thumb_background.to_bevy()),
        ))
        .id()
}

pub(crate) fn sync_range_visuals(
    fields: Query<(Entity, &InputField, &RangeState), Or<(Changed<InputField>, Added<InputField>)>>,
    track_nodes: Query<&ComputedNode, With<RangeTrack>>,
    thumb_nodes: Query<&ComputedNode, With<RangeThumb>>,
    mut nodes: Query<&mut Node>,
) {
    for (_entity, field, range_state) in &fields {
        let Ok(track_node) = track_nodes.get(range_state.track) else {
            continue;
        };
        let thumb_size = thumb_nodes
            .get(range_state.thumb)
            .map(computed_node_logical_width)
            .unwrap_or_else(|_| range_thumb_size());
        let thumb_height = thumb_nodes
            .get(range_state.thumb)
            .map(computed_node_logical_height)
            .unwrap_or(thumb_size);
        let min = field.min.unwrap_or(0.0);
        let max = field.max.unwrap_or(1.0);
        let value = field.numeric_value().unwrap_or(min);
        let progress = range_progress(value, min, max);
        let inset = range_track_inset();
        let track_width = computed_node_logical_width(track_node);
        let track_height = computed_node_logical_height(track_node);
        let travel = (track_width - inset * 2.0 - thumb_size).max(1.0);
        let fill_width = inset + thumb_size * 0.5 + travel * progress;
        let thumb_left = inset + travel * progress;
        let thumb_top = centered_thumb_top(track_height, thumb_height);

        if let Ok(mut fill_node) = nodes.get_mut(range_state.fill) {
            fill_node.width = Px(snap_slider_pixel(fill_width.max(0.0)));
        }
        if let Ok(mut thumb_node) = nodes.get_mut(range_state.thumb) {
            thumb_node.left = Px(snap_slider_pixel(thumb_left.max(0.0)));
            thumb_node.top = Px(snap_slider_pixel(thumb_top));
        }
    }
}

pub(super) fn range_track_press(
    mut event: On<Pointer<Press>>,
    tracks: Query<(&RangeTrack, &ComputedNode, &UiGlobalTransform)>,
    mut fields: Query<(&mut InputField, Has<DisabledInput>)>,
    range_states: Query<&RangeState>,
    mut value_changed: MessageWriter<InputValueChangedMessage>,
    thumbs: Query<&ComputedNode, With<RangeThumb>>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    let Ok((track, node, transform)) = tracks.get(event.entity) else {
        return;
    };
    event.propagate(false);
    let Ok((mut field, disabled)) = fields.get_mut(track.input) else {
        return;
    };
    if disabled {
        return;
    }
    let range_state = range_states.get(track.input).expect("range state missing");
    let thumb_size = thumbs
        .get(range_state.thumb)
        .map(computed_node_logical_width)
        .unwrap_or_else(|_| range_thumb_size());
    let value = range_value_from_pointer(
        event.pointer_location.position,
        node,
        transform,
        &field,
        thumb_size,
    );
    commit_range_value(track.input, &mut field, value, &mut value_changed);
}

pub(super) fn range_track_drag_start(mut event: On<Pointer<DragStart>>) {
    if event.button != PointerButton::Primary {
        return;
    }
    event.propagate(false);
}

pub(super) fn range_track_drag(
    mut event: On<Pointer<Drag>>,
    tracks: Query<(&RangeTrack, &ComputedNode, &UiGlobalTransform)>,
    mut fields: Query<(&mut InputField, Has<DisabledInput>)>,
    range_states: Query<&RangeState>,
    mut value_changed: MessageWriter<InputValueChangedMessage>,
    thumbs: Query<&ComputedNode, With<RangeThumb>>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    let Ok((track, node, transform)) = tracks.get(event.entity) else {
        return;
    };
    event.propagate(false);
    let Ok((mut field, disabled)) = fields.get_mut(track.input) else {
        return;
    };
    if disabled {
        return;
    }
    let range_state = range_states.get(track.input).expect("range state missing");
    let thumb_size = thumbs
        .get(range_state.thumb)
        .map(computed_node_logical_width)
        .unwrap_or_else(|_| range_thumb_size());
    let value = range_value_from_pointer(
        event.pointer_location.position,
        node,
        transform,
        &field,
        thumb_size,
    );
    commit_range_value(track.input, &mut field, value, &mut value_changed);
}

pub(super) fn range_track_drag_end(mut event: On<Pointer<DragEnd>>) {
    if event.button != PointerButton::Primary {
        return;
    }
    event.propagate(false);
}

fn commit_range_value(
    entity: Entity,
    field: &mut InputField,
    value: f32,
    value_changed: &mut MessageWriter<InputValueChangedMessage>,
) {
    let snapped = snap_numeric_value(value, field.min, field.max, field.step);
    let next_value = format_numeric_value(snapped, field.step);
    if field.value() == next_value {
        return;
    }
    field.set_value(next_value.clone());
    push_range_value_changed(value_changed, entity, &field.name, next_value);
}

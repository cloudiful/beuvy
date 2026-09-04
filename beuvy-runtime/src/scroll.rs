use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::Scroll;
use bevy::prelude::*;

#[derive(Component, Default, Debug, Clone, Copy)]
pub struct MouseWheelScroll;

pub fn scroll_container_node(mut node: Node) -> Node {
    node.min_width = Val::Px(0.0);
    node.min_height = Val::Px(0.0);
    node.overflow = Overflow::scroll_y();
    node.scrollbar_width = crate::style::scrollbar_width();
    node
}

pub(crate) fn materialize_scroll_containers(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Node, Has<MouseWheelScroll>), Or<(Added<Node>, Changed<Node>)>>,
) {
    for (entity, mut node, has_mouse_wheel_scroll) in &mut query {
        let scroll_x = node.overflow.x == OverflowAxis::Scroll;
        let scroll_y = node.overflow.y == OverflowAxis::Scroll;
        let is_scroll_container = scroll_x || scroll_y;
        if !is_scroll_container {
            if has_mouse_wheel_scroll {
                commands.entity(entity).remove::<MouseWheelScroll>();
            }
            continue;
        }

        // Only touch Node fields when they actually differ to avoid
        // marking Changed<Node> every frame and self-triggering.
        let desired_min = Val::Px(0.0);
        if node.min_width != desired_min {
            node.min_width = desired_min;
        }
        if node.min_height != desired_min {
            node.min_height = desired_min;
        }
        let desired_scrollbar = crate::style::scrollbar_width();
        if (node.scrollbar_width - desired_scrollbar).abs() > f32::EPSILON {
            node.scrollbar_width = desired_scrollbar;
        }
        commands
            .entity(entity)
            .try_insert_if_new((ScrollPosition::default(), MouseWheelScroll));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materialize_scroll_containers_adds_scroll_components() {
        let mut app = App::new();
        app.add_systems(Update, materialize_scroll_containers);
        let entity = app
            .world_mut()
            .spawn(Node {
                overflow: Overflow::scroll_y(),
                ..default()
            })
            .id();

        app.update();

        let entity_ref = app.world().entity(entity);
        assert!(entity_ref.contains::<MouseWheelScroll>());
        assert!(entity_ref.contains::<ScrollPosition>());
        let node = entity_ref.get::<Node>().expect("scroll node");
        assert_eq!(node.min_width, Val::Px(0.0));
        assert_eq!(node.min_height, Val::Px(0.0));
        assert_eq!(node.scrollbar_width, crate::style::scrollbar_width());
    }

    #[test]
    fn materialize_scroll_containers_preserves_existing_scroll_position() {
        let mut app = App::new();
        app.add_systems(Update, materialize_scroll_containers);
        let entity = app
            .world_mut()
            .spawn((
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                MouseWheelScroll,
                ScrollPosition(Vec2::new(0.0, 24.0)),
            ))
            .id();

        app.update();
        assert_eq!(
            app.world()
                .get::<ScrollPosition>(entity)
                .expect("scroll position")
                .0,
            Vec2::new(0.0, 24.0)
        );

        app.world_mut()
            .get_mut::<Node>(entity)
            .expect("scroll node")
            .width = Val::Px(320.0);
        app.update();

        assert_eq!(
            app.world()
                .get::<ScrollPosition>(entity)
                .expect("scroll position")
                .0,
            Vec2::new(0.0, 24.0),
            "Node changes must not reset an existing scroll offset"
        );
    }
}

pub(crate) fn handle_mouse_wheel_scroll(
    mut event: On<Pointer<Scroll>>,
    mut query: Query<(
        &mut ScrollPosition,
        &Node,
        &ComputedNode,
        Has<MouseWheelScroll>,
    )>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    let Ok((mut scroll_position, node, computed, enabled)) = query.get_mut(event.entity) else {
        return;
    };
    if !enabled {
        return;
    }

    let line_height = crate::style::font_size_control() * 1.5;
    let mut delta = -Vec2::new(event.x, event.y);
    if event.unit == MouseScrollUnit::Line {
        delta *= line_height;
    }

    if keyboard_input.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        std::mem::swap(&mut delta.x, &mut delta.y);
    }

    let max_offset = (computed.content_size() - computed.size()).max(Vec2::ZERO)
        * computed.inverse_scale_factor();

    let scroll_position = &mut scroll_position.0;
    if node.overflow.x == OverflowAxis::Scroll && delta.x != 0.0 {
        let next_x = (scroll_position.x + delta.x).clamp(0.0, max_offset.x);
        if next_x != scroll_position.x {
            scroll_position.x = next_x;
            delta.x = 0.0;
        }
    }

    if node.overflow.y == OverflowAxis::Scroll && delta.y != 0.0 {
        let next_y = (scroll_position.y + delta.y).clamp(0.0, max_offset.y);
        if next_y != scroll_position.y {
            scroll_position.y = next_y;
            delta.y = 0.0;
        }
    }

    if delta == Vec2::ZERO {
        event.propagate(false);
    }
}

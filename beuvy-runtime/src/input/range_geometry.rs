use super::InputField;
use bevy::math::Rect;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

pub(super) const RANGE_TRACK_WIDTH: f32 = 240.0;
pub(super) const RANGE_TRACK_HEIGHT: f32 = 32.0;
const RANGE_THUMB_VISUAL_NUDGE_Y: f32 = -1.0;
const RANGE_THUMB_PADDING: f32 = 4.0;

pub(super) fn range_track_inset() -> f32 {
    crate::style::regular_border_width()
}

pub(super) fn range_thumb_size() -> f32 {
    (RANGE_TRACK_HEIGHT - range_track_inset() * 2.0 - RANGE_THUMB_PADDING * 2.0).max(12.0)
}

pub(super) fn centered_thumb_top(track_height: f32, thumb_size: f32) -> f32 {
    ((track_height - thumb_size) * 0.5 + RANGE_THUMB_VISUAL_NUDGE_Y).max(0.0)
}

pub(super) fn snap_slider_pixel(value: f32) -> f32 {
    value.round()
}

pub(super) fn computed_node_logical_width(node: &ComputedNode) -> f32 {
    node.size().x * node.inverse_scale_factor()
}

pub(super) fn computed_node_logical_height(node: &ComputedNode) -> f32 {
    node.size().y * node.inverse_scale_factor()
}

fn node_global_rect(computed: &ComputedNode, transform: &UiGlobalTransform) -> Rect {
    let (_, _, center) = transform.to_scale_angle_translation();
    Rect::from_center_size(center, computed.size())
}

pub(super) fn node_logical_rect(computed: &ComputedNode, transform: &UiGlobalTransform) -> Rect {
    let physical = node_global_rect(computed, transform);
    let inverse = computed.inverse_scale_factor();
    Rect {
        min: physical.min * inverse,
        max: physical.max * inverse,
    }
}

pub(super) fn range_value_from_pointer(
    pointer_position: Vec2,
    node: &ComputedNode,
    transform: &UiGlobalTransform,
    field: &InputField,
    thumb_size: f32,
) -> f32 {
    let logical_rect = node_logical_rect(node, transform);
    let track_width = logical_rect.max.x - logical_rect.min.x;
    let x_from_left = pointer_position.x - logical_rect.min.x;
    let adjusted_x = x_from_left - range_track_inset() - thumb_size * 0.5;
    let travel = (track_width - range_track_inset() * 2.0 - thumb_size).max(1.0);
    let progress = (adjusted_x / travel).clamp(0.0, 1.0);
    let min = field.min.unwrap_or(0.0);
    let max = field.max.unwrap_or(1.0);
    min + progress * (max - min)
}

#[cfg(test)]
mod tests {
    use super::super::value::{format_numeric_value, snap_numeric_value};
    use super::*;
    use crate::input::edit::TextEditState;

    fn range_field(min: f32, max: f32, step: f32, value: &str) -> InputField {
        InputField {
            name: "range".to_string(),
            input_type: super::super::InputType::Range,
            checked: false,
            placeholder: String::new(),
            viewport_entity: None,
            text_entity: None,
            selection_entity: None,
            caret_entity: None,
            edit_state: TextEditState::with_text(value),
            initial_value: value.to_string(),
            initial_checked: false,
            min: Some(min),
            max: Some(max),
            step: Some(step),
            caret_blink_resume_at: 0.0,
            preferred_caret_x: None,
            undo_stack: crate::input::UndoStack::default(),
        }
    }

    fn computed_node(logical_width: f32, scale: f32) -> ComputedNode {
        ComputedNode {
            size: Vec2::new(logical_width * scale, RANGE_TRACK_HEIGHT * scale),
            inverse_scale_factor: scale.recip(),
            ..default()
        }
    }

    fn transform_for_center(logical_center_x: f32, scale: f32) -> UiGlobalTransform {
        UiGlobalTransform::from_translation(Vec2::new(logical_center_x * scale, 0.0))
    }

    fn pointer_for_logical_x(logical_center_x: f32, x_from_left: f32) -> Vec2 {
        Vec2::new(
            logical_center_x - RANGE_TRACK_WIDTH * 0.5 + x_from_left,
            0.0,
        )
    }

    fn track_travel() -> f32 {
        RANGE_TRACK_WIDTH - range_track_inset() * 2.0 - range_thumb_size()
    }

    fn x_at_progress(progress: f32) -> f32 {
        range_track_inset() + range_thumb_size() * 0.5 + track_travel() * progress
    }

    fn value_at(logical_center_x: f32, scale: f32, x_from_left: f32, field: &InputField) -> f32 {
        range_value_from_pointer(
            pointer_for_logical_x(logical_center_x, x_from_left),
            &computed_node(RANGE_TRACK_WIDTH, scale),
            &transform_for_center(logical_center_x, scale),
            field,
            range_thumb_size(),
        )
    }

    #[test]
    fn node_logical_rect_uses_transform_center_and_inverse_scale() {
        let node = computed_node(RANGE_TRACK_WIDTH, 2.0);
        let transform = transform_for_center(320.0, 2.0);
        let rect = node_logical_rect(&node, &transform);

        assert!((rect.min.x - (320.0 - RANGE_TRACK_WIDTH * 0.5)).abs() < 0.001);
        assert!((rect.max.x - (320.0 + RANGE_TRACK_WIDTH * 0.5)).abs() < 0.001);
    }

    #[test]
    fn computed_node_logical_size_uses_inverse_scale_factor() {
        let node = computed_node(RANGE_TRACK_WIDTH, 1.3);

        assert!((computed_node_logical_width(&node) - RANGE_TRACK_WIDTH).abs() < 0.001);
        assert!((computed_node_logical_height(&node) - RANGE_TRACK_HEIGHT).abs() < 0.001);
    }

    #[test]
    fn range_value_from_pointer_maps_midpoint() {
        let field = range_field(0.0, 100.0, 10.0, "0");

        assert!((value_at(0.0, 1.0, x_at_progress(0.5), &field) - 50.0).abs() < 0.001);
        assert!((value_at(320.0, 1.0, x_at_progress(0.5), &field) - 50.0).abs() < 0.001);
    }

    #[test]
    fn range_value_from_pointer_clamps_at_track_bounds() {
        let field = range_field(0.0, 100.0, 10.0, "0");

        assert!(value_at(0.0, 1.0, x_at_progress(0.0), &field).abs() < 0.001);
        assert!((value_at(0.0, 1.0, x_at_progress(1.0), &field) - 100.0).abs() < 0.001);
        assert!(value_at(0.0, 1.0, -40.0, &field).abs() < 0.001);
        assert!((value_at(0.0, 1.0, RANGE_TRACK_WIDTH + 40.0, &field) - 100.0).abs() < 0.001);
    }

    #[test]
    fn range_value_from_pointer_maps_step_10_and_step_0_1() {
        let coarse = range_field(0.0, 100.0, 10.0, "0");
        let raw = value_at(0.0, 1.0, x_at_progress(0.74), &coarse);
        assert_eq!(
            format_numeric_value(
                snap_numeric_value(raw, Some(0.0), Some(100.0), Some(10.0)),
                Some(10.0)
            ),
            "70"
        );

        let fine = range_field(0.0, 1.0, 0.1, "0");
        let raw = value_at(0.0, 1.0, x_at_progress(0.74), &fine);
        assert_eq!(
            format_numeric_value(
                snap_numeric_value(raw, Some(0.0), Some(1.0), Some(0.1)),
                Some(0.1)
            ),
            "0.7"
        );
    }

    #[test]
    fn range_value_from_pointer_keeps_logical_progress_under_ui_scale() {
        let field = range_field(0.0, 100.0, 10.0, "0");

        for progress in [0.0, 0.25, 0.5, 0.74, 1.0] {
            let x_from_left = x_at_progress(progress);
            let baseline = value_at(0.0, 1.0, x_from_left, &field);
            for scale in [1.3, 2.0] {
                let scaled = value_at(0.0, scale, x_from_left, &field);
                assert!(
                    (scaled - baseline).abs() < 0.001,
                    "progress {progress} scale {scale} produced {scaled}, expected {baseline}"
                );
            }
        }
    }

    #[test]
    fn range_value_from_pointer_ignores_node_transform_scale() {
        let field = range_field(0.0, 100.0, 10.0, "0");
        let pointer = pointer_for_logical_x(0.0, x_at_progress(0.5));
        let node = computed_node(RANGE_TRACK_WIDTH, 1.0);

        let identity = UiGlobalTransform::default();
        let node_scaled = UiGlobalTransform::from_scale(Vec2::splat(2.0));
        let unscaled_value =
            range_value_from_pointer(pointer, &node, &identity, &field, range_thumb_size());
        let scaled_value =
            range_value_from_pointer(pointer, &node, &node_scaled, &field, range_thumb_size());

        assert!((scaled_value - unscaled_value).abs() < 0.001);
    }

    #[test]
    fn centered_thumb_top_applies_visual_nudge() {
        let top = centered_thumb_top(RANGE_TRACK_HEIGHT, range_thumb_size());

        assert!(top < (RANGE_TRACK_HEIGHT - range_thumb_size()) * 0.5);
        assert!(top >= 0.0);
    }

    #[test]
    fn snap_slider_pixel_rounds_to_nearest_pixel() {
        assert_eq!(snap_slider_pixel(3.4), 3.0);
        assert_eq!(snap_slider_pixel(3.5), 4.0);
    }
}

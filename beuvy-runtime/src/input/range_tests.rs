use super::range::{
    range_track_drag, range_track_drag_end, range_track_drag_start, range_track_press,
};
use super::range_geometry::{
    RANGE_TRACK_HEIGHT, RANGE_TRACK_WIDTH, range_thumb_size, range_track_inset,
};
use super::{
    DisabledInput, InputField, InputType, InputValueChangedMessage, RangeState, RangeThumb,
    RangeTrack, TextEditState, UndoStack,
};
use bevy::camera::NormalizedRenderTarget;
use bevy::ecs::message::Messages;
use bevy::picking::backend::HitData;
use bevy::picking::events::{Drag, DragEnd, DragStart, Press};
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

fn range_field(min: f32, max: f32, step: f32, value: &str) -> InputField {
    InputField {
        name: "range".to_string(),
        input_type: InputType::Range,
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
        undo_stack: UndoStack::default(),
    }
}

fn computed_node(logical_width: f32, scale: f32) -> ComputedNode {
    ComputedNode {
        size: Vec2::new(logical_width * scale, RANGE_TRACK_HEIGHT * scale),
        inverse_scale_factor: scale.recip(),
        ..default()
    }
}

fn track_travel() -> f32 {
    RANGE_TRACK_WIDTH - range_track_inset() * 2.0 - range_thumb_size()
}

fn pointer_x_at_progress(progress: f32) -> f32 {
    let x_from_left = range_track_inset() + range_thumb_size() * 0.5 + track_travel() * progress;
    -RANGE_TRACK_WIDTH * 0.5 + x_from_left
}

fn pointer_location(x: f32) -> Location {
    Location {
        target: NormalizedRenderTarget::None {
            width: 1280,
            height: 720,
        },
        position: Vec2::new(x, 0.0),
    }
}

fn hit() -> HitData {
    HitData::new(Entity::PLACEHOLDER, 0.0, None, None)
}

struct RangeFixture {
    app: App,
    input: Entity,
    track: Entity,
}

fn range_fixture(field: InputField) -> RangeFixture {
    let mut app = App::new();
    app.init_resource::<Messages<InputValueChangedMessage>>();

    let thumb = app
        .world_mut()
        .spawn((RangeThumb, computed_node(range_thumb_size(), 1.0)))
        .id();
    let input = app.world_mut().spawn(field).id();
    let track = app
        .world_mut()
        .spawn((
            computed_node(RANGE_TRACK_WIDTH, 1.0),
            UiGlobalTransform::default(),
        ))
        .observe(range_track_press)
        .observe(range_track_drag_start)
        .observe(range_track_drag)
        .observe(range_track_drag_end)
        .id();
    app.world_mut()
        .entity_mut(track)
        .insert(RangeTrack { input });
    app.world_mut().entity_mut(input).insert(RangeState {
        track,
        fill: Entity::PLACEHOLDER,
        thumb,
    });

    RangeFixture { app, input, track }
}

fn trigger_press(fixture: &mut RangeFixture, button: PointerButton, x: f32) {
    fixture.app.world_mut().trigger(Pointer::new(
        PointerId::Mouse,
        pointer_location(x),
        Press {
            button,
            hit: hit(),
            count: 1,
        },
        fixture.track,
    ));
}

fn trigger_drag_start(fixture: &mut RangeFixture, button: PointerButton) {
    fixture.app.world_mut().trigger(Pointer::new(
        PointerId::Mouse,
        pointer_location(0.0),
        DragStart { button, hit: hit() },
        fixture.track,
    ));
}

fn trigger_drag(fixture: &mut RangeFixture, button: PointerButton, x: f32) {
    // Distance stays deliberately wrong: only the absolute pointer location may drive the value.
    fixture.app.world_mut().trigger(Pointer::new(
        PointerId::Mouse,
        pointer_location(x),
        Drag {
            button,
            distance: Vec2::splat(9999.0),
            delta: Vec2::splat(9999.0),
        },
        fixture.track,
    ));
}

fn trigger_drag_end(fixture: &mut RangeFixture, button: PointerButton) {
    fixture.app.world_mut().trigger(Pointer::new(
        PointerId::Mouse,
        pointer_location(0.0),
        DragEnd {
            button,
            distance: Vec2::splat(9999.0),
        },
        fixture.track,
    ));
}

fn press_at(fixture: &mut RangeFixture, x: f32) {
    trigger_press(fixture, PointerButton::Primary, x);
}

fn drag_at(fixture: &mut RangeFixture, x: f32) {
    trigger_drag(fixture, PointerButton::Primary, x);
}

fn field_value(fixture: &RangeFixture) -> String {
    fixture
        .app
        .world()
        .entity(fixture.input)
        .get::<InputField>()
        .expect("input field")
        .value()
        .to_string()
}

fn changed_values(fixture: &RangeFixture) -> Vec<String> {
    fixture
        .app
        .world()
        .resource::<Messages<InputValueChangedMessage>>()
        .iter_current_update_messages()
        .map(|message| message.value.clone())
        .collect()
}

#[test]
fn continuous_drag_updates_every_pointer_position_to_the_right() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));
    let progress = [0.14, 0.34, 0.54, 0.74, 0.94];
    let expected = ["10", "30", "50", "70", "90"];

    press_at(&mut fixture, pointer_x_at_progress(0.0));
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    for (progress, expected) in progress.iter().zip(expected) {
        drag_at(&mut fixture, pointer_x_at_progress(*progress));
        assert_eq!(field_value(&fixture), expected);
    }

    assert_eq!(changed_values(&fixture), expected);
}

#[test]
fn continuous_drag_updates_every_pointer_position_to_the_left() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "100"));
    let progress = [0.94, 0.74, 0.54, 0.34, 0.14];
    let expected = ["90", "70", "50", "30", "10"];

    press_at(&mut fixture, pointer_x_at_progress(1.0));
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    for (progress, expected) in progress.iter().zip(expected) {
        drag_at(&mut fixture, pointer_x_at_progress(*progress));
        assert_eq!(field_value(&fixture), expected);
    }

    assert_eq!(changed_values(&fixture), expected);
}

#[test]
fn continuous_drag_updates_fractional_step_values() {
    let mut fixture = range_fixture(range_field(0.0, 1.0, 0.1, "0.0"));
    let progress = [0.14, 0.34, 0.54, 0.74, 0.94];
    let expected = ["0.1", "0.3", "0.5", "0.7", "0.9"];

    press_at(&mut fixture, pointer_x_at_progress(0.0));
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    for (progress, expected) in progress.iter().zip(expected) {
        drag_at(&mut fixture, pointer_x_at_progress(*progress));
        assert_eq!(field_value(&fixture), expected);
    }

    assert_eq!(changed_values(&fixture), expected);
}

#[test]
fn continuous_drag_clamps_beyond_both_track_bounds() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "50"));

    press_at(&mut fixture, pointer_x_at_progress(0.5));
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    for progress in [-0.35, -0.2, -0.05] {
        drag_at(&mut fixture, pointer_x_at_progress(progress));
        assert_eq!(field_value(&fixture), "0");
    }
    for progress in [1.05, 1.2, 1.35] {
        drag_at(&mut fixture, pointer_x_at_progress(progress));
        assert_eq!(field_value(&fixture), "100");
    }

    assert_eq!(changed_values(&fixture), ["0", "100"]);
}

#[test]
fn non_primary_pointer_events_do_not_change_value() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));
    let x = pointer_x_at_progress(0.6);

    trigger_press(&mut fixture, PointerButton::Secondary, x);
    trigger_drag_start(&mut fixture, PointerButton::Secondary);
    trigger_drag(&mut fixture, PointerButton::Secondary, x);
    trigger_drag_end(&mut fixture, PointerButton::Secondary);

    assert_eq!(field_value(&fixture), "0");
    assert!(changed_values(&fixture).is_empty());
}

#[derive(Resource, Default)]
struct AncestorPointerCounts {
    press: usize,
    drag: usize,
}

fn ancestor_counts(fixture: &RangeFixture) -> (usize, usize) {
    let counts = fixture.app.world().resource::<AncestorPointerCounts>();
    (counts.press, counts.drag)
}

fn on_press(_event: On<Pointer<Press>>, mut counts: ResMut<AncestorPointerCounts>) {
    counts.press += 1;
}

fn on_drag(_event: On<Pointer<Drag>>, mut counts: ResMut<AncestorPointerCounts>) {
    counts.drag += 1;
}

fn watch_ancestor(fixture: &mut RangeFixture) {
    // PointerTraversal queries Window, so it must be registered for propagation to run in a bare App.
    fixture
        .app
        .world_mut()
        .register_component::<bevy::window::Window>();
    let ancestor = fixture.app.world_mut().spawn_empty().id();
    let world = fixture.app.world_mut();
    world.entity_mut(ancestor).add_child(fixture.track);
    world.entity_mut(ancestor).observe(on_press);
    world.entity_mut(ancestor).observe(on_drag);
    world.insert_resource(AncestorPointerCounts::default());
}

#[test]
fn disabled_range_ignores_pointer_events() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));
    let world = fixture.app.world_mut();
    world.entity_mut(fixture.input).insert(DisabledInput);

    let x = pointer_x_at_progress(0.6);
    press_at(&mut fixture, x);
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    drag_at(&mut fixture, x);

    assert_eq!(field_value(&fixture), "0");
    assert!(changed_values(&fixture).is_empty());
}

#[test]
fn non_range_input_pointer_events_do_not_change_range_value() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));
    let mut text_field = range_field(0.0, 100.0, 10.0, "42");
    text_field.input_type = InputType::Text;
    let text_input = fixture
        .app
        .world_mut()
        .spawn(text_field)
        .observe(range_track_press)
        .observe(range_track_drag)
        .id();

    fixture.app.world_mut().trigger(Pointer::new(
        PointerId::Mouse,
        pointer_location(pointer_x_at_progress(0.9)),
        Press {
            button: PointerButton::Primary,
            hit: hit(),
            count: 1,
        },
        text_input,
    ));

    assert!(fixture.app.world().get::<RangeState>(text_input).is_none());
    assert_eq!(field_value(&fixture), "0");
    assert!(changed_values(&fixture).is_empty());
}

#[test]
fn primary_drag_end_allows_a_new_press_and_drag_round() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));

    for (start, target) in [(0.0, 0.3), (0.3, 0.7)] {
        press_at(&mut fixture, pointer_x_at_progress(start));
        trigger_drag_start(&mut fixture, PointerButton::Primary);
        drag_at(&mut fixture, pointer_x_at_progress(target));
        trigger_drag_end(&mut fixture, PointerButton::Primary);
    }

    assert_eq!(field_value(&fixture), "70");
    assert_eq!(changed_values(&fixture), ["30", "70"]);
}

#[test]
fn repeated_positions_and_missing_step_do_not_publish_duplicates() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));
    press_at(&mut fixture, pointer_x_at_progress(0.10));
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    for progress in [0.10, 0.12, 0.14] {
        drag_at(&mut fixture, pointer_x_at_progress(progress));
    }
    assert_eq!(field_value(&fixture), "10");
    assert_eq!(changed_values(&fixture), ["10"]);

    let mut field = range_field(0.0, 100.0, 1.0, "0");
    field.step = None;
    let mut fixture = range_fixture(field);
    press_at(&mut fixture, pointer_x_at_progress(0.25));
    trigger_drag_start(&mut fixture, PointerButton::Primary);
    drag_at(&mut fixture, pointer_x_at_progress(0.5));
    drag_at(&mut fixture, pointer_x_at_progress(0.5));
    assert_eq!(field_value(&fixture), "50");
    assert_eq!(changed_values(&fixture), ["25", "50"]);
}

#[test]
fn range_handlers_stop_propagation_only_for_primary_buttons() {
    let mut fixture = range_fixture(range_field(0.0, 100.0, 10.0, "0"));
    watch_ancestor(&mut fixture);

    press_at(&mut fixture, pointer_x_at_progress(0.5));
    drag_at(&mut fixture, pointer_x_at_progress(0.6));
    assert_eq!(ancestor_counts(&fixture), (0, 0));

    let x = pointer_x_at_progress(0.5);
    trigger_press(&mut fixture, PointerButton::Secondary, x);
    trigger_drag(&mut fixture, PointerButton::Secondary, x);
    assert_eq!(ancestor_counts(&fixture), (1, 1));
}

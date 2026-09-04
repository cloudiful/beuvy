//! Shared headless helpers for picker tests.
use super::{AddDatePicker, PickerPlugin};
use beuvy_runtime::button::{Button, ButtonClickMessage, ButtonLabel};
use bevy::camera::NormalizedRenderTarget;
use bevy::ecs::message::Messages;
use bevy::input::ButtonInput;
use bevy::picking::backend::HitData;
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::prelude::*;
use std::time::Duration;

pub(crate) fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_plugins(PickerPlugin);
    app.init_resource::<ButtonInput<KeyCode>>();
    app.update();
    app
}

pub(crate) fn flush(app: &mut App) {
    for _ in 0..6 {
        app.update();
    }
}

pub(crate) fn spawn_date(app: &mut App, builder: AddDatePicker) -> Entity {
    let entity = app.world_mut().spawn(builder).id();
    flush(app);
    entity
}

pub(crate) fn click_button(app: &mut App, entity: Entity) {
    let button = app
        .world()
        .get::<Button>(entity)
        .cloned()
        .unwrap_or(Button {
            name: String::new(),
            button_type: default(),
        });
    app.world_mut()
        .resource_mut::<Messages<ButtonClickMessage>>()
        .write(ButtonClickMessage { button, entity });
}

pub(crate) fn foreign_click(app: &mut App, entity: Entity) {
    let location = Location {
        target: NormalizedRenderTarget::None {
            width: 800,
            height: 600,
        },
        position: Vec2::ZERO,
    };
    let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
    let event = bevy::picking::events::Click {
        button: PointerButton::Primary,
        hit,
        duration: Duration::from_millis(0),
        count: 1,
    };
    let pointer = Pointer::new(PointerId::Mouse, location, event, entity);
    app.world_mut()
        .resource_mut::<Messages<Pointer<Click>>>()
        .write(pointer);
}

pub(crate) fn trigger_label(app: &App, trigger: Entity) -> String {
    let label_entity = app
        .world()
        .get::<ButtonLabel>(trigger)
        .map(|label| label.entity);
    if let Some(label_entity) = label_entity {
        if let Some(add) = app
            .world()
            .get::<beuvy_runtime::text::AddText>(label_entity)
        {
            return add.text.clone();
        }
        if let Some(text) = app.world().get::<Text>(label_entity) {
            return text.0.clone();
        }
    }
    String::new()
}

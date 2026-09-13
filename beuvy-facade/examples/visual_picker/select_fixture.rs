//! Visible semantic select fixture for the multi-step screenshot scenario.
//!
//! Built from raw runtime components so the scenario needs no asset pipeline;
//! the select root carries [`UiTestId`], which is the only addressing the
//! testkit uses. No screen coordinates are involved.

use beuvy::button::{Button, ButtonType};
use beuvy::select::SelectOptionState;
use beuvy::{Select, SelectPanel};
use beuvy_automation::UiTestId;
use bevy::prelude::*;

/// Spawns the camera and the tagged select card.
pub fn spawn_fixture(mut commands: Commands) {
    commands.spawn(Camera2d);
    let options = ["en", "zh"]
        .into_iter()
        .map(|option| {
            let entity = commands
                .spawn((
                    Button {
                        name: format!("language-{option}"),
                        button_type: ButtonType::Button,
                    },
                    Node {
                        width: Val::Px(220.0),
                        height: Val::Px(32.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(226, 232, 240)),
                ))
                .id();
            SelectOptionState {
                entity,
                value: option.to_string(),
                text: option.to_string(),
                localized_text: None,
                localized_text_format: None,
                disabled: false,
            }
        })
        .collect::<Vec<_>>();
    let option_entities: Vec<Entity> = options.iter().map(|state| state.entity).collect();
    let panel = commands
        .spawn((
            Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            SelectPanel,
        ))
        .id();
    let trigger = commands
        .spawn((
            Button {
                name: "language_trigger".to_string(),
                button_type: ButtonType::Button,
            },
            Node {
                width: Val::Px(220.0),
                height: Val::Px(40.0),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(191, 219, 254)),
        ))
        .id();
    let select_root = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            Select {
                name: "language".to_string(),
                value: "en".to_string(),
                initial_value: "en".to_string(),
                options,
                panel,
                trigger,
                chevron_glyph: Entity::PLACEHOLDER,
                open: false,
                disabled: false,
            },
            UiTestId("language".to_string()),
        ))
        .id();
    commands.entity(select_root).add_children(&[trigger, panel]);
    commands.entity(panel).add_children(&option_entities);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                top: Val::Px(24.0),
                width: Val::Px(260.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(248, 250, 252)),
        ))
        .add_child(select_root);
}

//! Minimal automation example: a headless semantic UI plus the localhost BRP
//! debug surface.
//!
//! Run with `cargo run -p beuvy --example automation_brp --features automation`
//! and drive it over HTTP at `http://127.0.0.1:15702/`. The select is tagged
//! with test id `language`, so `beuvy/ui/action` can select `zh` semantically.

use beuvy::automation::UiAutomationPlugin;
use beuvy::automation::UiTestId;
use beuvy::automation::brp::{
    BeuvyBrpPlugin, BrpExtrasPlugin, RemotePlugin, localhost_http_plugin,
};
use beuvy::button::{Button, ButtonType};
use beuvy::select::SelectOptionState;
use beuvy::{Select, SelectPanel};
use bevy::prelude::*;
use bevy::window::{ExitCondition, WindowPlugin};

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // `bevy_brp_extras` drives synthetic keyboard/mouse input, so the
        // input and window messages must exist even in this windowless example.
        .add_plugins(bevy::input::InputPlugin)
        .add_plugins(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..default()
        })
        .add_plugins(UiAutomationPlugin)
        .add_plugins(RemotePlugin::default())
        .add_plugins(BrpExtrasPlugin::with_http_plugin(localhost_http_plugin()))
        .add_plugins(BeuvyBrpPlugin)
        .add_systems(Startup, spawn_fixture);
    app.run();
}

fn spawn_fixture(mut commands: Commands) {
    commands.spawn((
        Button {
            name: "save".to_string(),
            button_type: ButtonType::Button,
        },
        UiTestId("save".to_string()),
    ));
    spawn_language_select(&mut commands);
}

/// Builds a select with `en`/`zh` options directly, so the example needs no
/// asset pipeline and stays runnable headless.
fn spawn_language_select(commands: &mut Commands) {
    let panel = commands.spawn((Node::default(), SelectPanel)).id();
    let trigger = commands
        .spawn(Button {
            name: "language_trigger".to_string(),
            button_type: ButtonType::Button,
        })
        .id();
    let options = ["en", "zh"]
        .into_iter()
        .map(|option| {
            let entity = commands
                .spawn(Button {
                    name: format!("language-{option}"),
                    button_type: ButtonType::Button,
                })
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
        .collect();
    commands.spawn((
        Node::default(),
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
    ));
}

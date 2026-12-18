#[allow(dead_code)]
mod support;

use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeUiRuntimeValues, FontResource,
    NativeRegistry, set_action_resolver, spawn_declarative_ui_tree_collect_slots,
};
use bevy::prelude::*;

fn install_actions() {
    set_action_resolver(|name| {
        let action_id = match name {
            "settings" => "open",
            "reset" => "confirm",
            "back" => "back",
            "applyReset" => "apply",
            _ => return None,
        };
        Some(DeclarativeActionSpec {
            action_id,
            param_names: vec![],
        })
    });
}

fn main() {
    install_actions();
    let mut app = App::new();
    support::add_demo_plugins(&mut app, "Beuvy · Focus & overlays")
        .add_systems(PreStartup, setup)
        .add_systems(PreUpdate, update_menu);
    support::gallery::install(&mut app);
    app.run();
}

fn setup(mut commands: Commands, registry: Res<NativeRegistry>, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        assets.load(support::FONT_ASSET_PATH),
    ));
    let page = if std::env::args().any(|arg| arg == "--tsx") {
        registry.parse_tsx(include_str!("focus_overlay.tsx"))
    } else {
        registry.parse_vue(include_str!("focus_overlay.vue"))
    }
    .unwrap();
    commands
        .spawn(Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        })
        .with_children(|parent| {
            spawn_declarative_ui_tree_collect_slots(parent, &page, default());
        });
}

fn update_menu(
    mut actions: MessageReader<DeclarativeActionMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    mut depth: Local<u8>,
    mut applied: Local<bool>,
) {
    for action in actions.read() {
        match action.action_id.as_str() {
            "open" => *depth = 1,
            "confirm" => *depth = 2,
            "back" => *depth = depth.saturating_sub(1),
            "apply" => {
                *depth = 0;
                *applied = true;
            }
            _ => (),
        }
    }
    values.set("settingsOpen", *depth > 0);
    values.set("confirmOpen", *depth > 1);
    values.set(
        "status",
        if *applied {
            "Defaults restored"
        } else {
            "Tab / D-pad to move · Enter to select · Esc to return"
        },
    );
}

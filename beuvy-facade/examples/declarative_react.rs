use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeEventData,
    DeclarativeUiBuildContext, DeclarativeUiPlugin, DeclarativeUiRuntimeValues, FontResource,
    PickerPlugin, UiKitPlugin, UiValue, parse_react_ui_asset, set_action_resolver,
    spawn_declarative_ui_tree_collect_slots,
};
use bevy::prelude::*;

const EQUIP: &str = "demo.equip";
const RENAME: &str = "demo.rename";

fn main() {
    set_action_resolver(|name| match name {
        "equip" => Some(DeclarativeActionSpec {
            action_id: EQUIP,
            param_names: vec!["name"],
        }),
        "rename" => Some(DeclarativeActionSpec {
            action_id: RENAME,
            param_names: vec![],
        }),
        _ => None,
    });

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../assets").into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Beuvy TSX example".into(),
                        resolution: (640, 480).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(UiKitPlugin)
        .add_plugins(PickerPlugin)
        .add_plugins(DeclarativeUiPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(PostUpdate, handle_actions)
        .run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        assets.load("fonts/NotoSansCJKsc-Regular.otf"),
    ));
    values.set("player.name", "Mira");
    values.set("ui.gear", "None");
    let page = parse_react_ui_asset(include_str!("declarative_react_page.tsx"))
        .expect("TSX page should parse");
    let items = UiValue::list(
        [("shield", "Iron shield"), ("bow", "Oak bow")].map(|(id, name)| {
            UiValue::object([("id", UiValue::from(id)), ("name", UiValue::from(name))])
        }),
    );
    let context =
        DeclarativeUiBuildContext::default().with_root(UiValue::object([("items", items)]));
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        })
        .with_children(|parent| {
            spawn_declarative_ui_tree_collect_slots(parent, &page, context);
        });
}

fn handle_actions(
    mut actions: MessageReader<DeclarativeActionMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
) {
    for action in actions.read() {
        match (action.action_id.as_str(), &action.event_data) {
            (EQUIP, DeclarativeEventData::Activate) => {
                if let Some(name) = action.params.get("name") {
                    values.set("ui.gear", name.clone());
                }
            }
            (RENAME, DeclarativeEventData::Input { value, .. }) => {
                values.set("player.name", value.clone());
            }
            _ => {}
        }
    }
}

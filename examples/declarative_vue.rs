use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeUiBuildContext,
    DeclarativeUiPlugin, DeclarativeUiRuntimeValues, FontResource, UiKitPlugin, UiValue,
    parse_declarative_ui_asset, set_action_resolver, spawn_declarative_ui_tree_collect_slots,
};
use bevy::prelude::*;

const PAGE_SOURCE: &str = include_str!("declarative_vue_page.vue");

fn main() {
    set_action_resolver(|name| match name {
        "setStatus" => Some(DeclarativeActionSpec {
            action_id: "demo.set_status",
            param_names: vec!["status"],
        }),
        _ => None,
    });

    App::new()
        .insert_resource(DeclarativeUiRuntimeValues::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "beuvy declarative example".to_string(),
                resolution: (1280, 860).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(UiKitPlugin)
        .add_plugins(DeclarativeUiPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Startup, seed_runtime_values)
        .add_systems(Update, handle_actions)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        asset_server.load("fonts/NotoSansCJKsc-Regular.otf"),
    ));

    let asset = parse_declarative_ui_asset(PAGE_SOURCE).expect("page should parse");
    let root_context = DeclarativeUiBuildContext::default().with_root(UiValue::object([
        ("title", UiValue::from("Beuvy Declarative Example")),
        (
            "subtitle",
            UiValue::from("Vue-style templates, Rust props and action dispatch"),
        ),
        (
            "items",
            UiValue::list([
                UiValue::object([
                    ("name", UiValue::from("Engine")),
                    ("count", UiValue::from(3_i32)),
                ]),
                UiValue::object([
                    ("name", UiValue::from("Shield")),
                    ("count", UiValue::from(8_i32)),
                ]),
                UiValue::object([
                    ("name", UiValue::from("Fuel")),
                    ("count", UiValue::from(42_i32)),
                ]),
            ]),
        ),
    ]));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(32.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb_u8(241, 245, 249)),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(980.0),
                        max_width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        border_radius: BorderRadius::all(Val::Px(18.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb_u8(203, 213, 225)),
                    BackgroundColor(Color::WHITE),
                ))
                .with_children(|panel| {
                    spawn_declarative_ui_tree_collect_slots(panel, &asset, root_context);
                });
        });
}

fn seed_runtime_values(mut values: ResMut<DeclarativeUiRuntimeValues>) {
    values.set("ui.search", "");
    values.set("ui.status", "Ready");
}

fn handle_actions(
    mut actions: MessageReader<DeclarativeActionMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
) {
    for action in actions.read() {
        if action.action_id != "demo.set_status" {
            continue;
        }
        if let Some(status) = action.params.get("status") {
            values.set("ui.status", status.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarative_vue_bilingual_page_parses() {
        set_action_resolver(|name| match name {
            "setStatus" => Some(DeclarativeActionSpec {
                action_id: "demo.set_status",
                param_names: vec!["status"],
            }),
            _ => None,
        });
        let asset = parse_declarative_ui_asset(PAGE_SOURCE)
            .expect("bilingual declarative page should parse");
        assert!(
            asset
                .root_state
                .iter()
                .any(|state| state.name == "localTab"),
            "page should keep localTab state"
        );
        let language = asset
            .root_state
            .iter()
            .find(|state| state.name == "language")
            .expect("page should declare language state");
        assert!(
            matches!(
                &language.value,
                beuvy::DeclarativeLiteral::String(value) if value == "en"
            ),
            "language should default to en"
        );
        assert!(
            PAGE_SOURCE.contains("let language = \"en\""),
            "page source should keep language initial value"
        );
        assert!(
            PAGE_SOURCE.contains("<header"),
            "page should contain header"
        );
        assert!(
            PAGE_SOURCE.contains("<footer"),
            "page should contain footer"
        );
        assert!(
            PAGE_SOURCE.contains("language = 'zh'"),
            "page should switch to chinese"
        );
        assert!(
            PAGE_SOURCE.contains("language = 'en'"),
            "page should switch back to english"
        );
        assert!(
            PAGE_SOURCE.contains("language === 'en'"),
            "page should toggle english branch"
        );
        assert!(
            PAGE_SOURCE.contains("language === 'zh'"),
            "page should toggle chinese branch"
        );
        assert!(
            PAGE_SOURCE.contains("</header>"),
            "page should close header"
        );
        assert!(
            PAGE_SOURCE.contains("</footer>"),
            "page should close footer"
        );
        assert!(
            PAGE_SOURCE.contains("h-[580px]"),
            "page should keep scroll viewport"
        );
        assert!(
            PAGE_SOURCE.contains("v-model"),
            "page should keep search binding"
        );
        assert!(
            PAGE_SOURCE.contains("setStatus"),
            "page should keep status action"
        );
        assert!(
            PAGE_SOURCE.contains("colspan"),
            "page should keep table colspan"
        );
        assert!(
            PAGE_SOURCE.contains("caption"),
            "page should keep table caption"
        );
        assert!(
            PAGE_SOURCE.contains("运行状态"),
            "page should keep chinese status copy"
        );
        assert!(
            PAGE_SOURCE.contains("Status:"),
            "page should contain english status copy"
        );
    }
}

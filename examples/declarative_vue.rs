use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeUiBuildContext,
    DeclarativeUiPlugin, DeclarativeUiRuntimeValues, FontResource, PickerPlugin, UiKitPlugin,
    UiValue, parse_declarative_ui_asset, set_action_resolver,
    spawn_declarative_ui_tree_collect_slots,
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
        .add_plugins(PickerPlugin)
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
                ..default()
            },
            BackgroundColor(Color::srgb_u8(241, 245, 249)),
        ))
        .with_children(|parent| {
            spawn_declarative_ui_tree_collect_slots(parent, &asset, root_context);
        });
}

fn seed_runtime_values(mut values: ResMut<DeclarativeUiRuntimeValues>) {
    values.set("ui.search", "");
    values.set("ui.status", "Ready");
    values.set("ui.trip_date", "2024-05-06");
    values.set("ui.trip_time", "09:30");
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
        let main_pos = PAGE_SOURCE.find("<main").expect("page should contain main");
        let header_pos = PAGE_SOURCE
            .find("<header")
            .expect("page should contain header");
        let section_pos = PAGE_SOURCE
            .find("<section")
            .expect("page should contain content region");
        let footer_pos = PAGE_SOURCE
            .find("<footer")
            .expect("page should contain footer");
        assert!(
            main_pos < header_pos && header_pos < section_pos && section_pos < footer_pos,
            "page shell order should be main, header, section, footer"
        );
        assert!(
            PAGE_SOURCE.contains("w-full h-full"),
            "page shell should fill viewport"
        );
        assert!(
            PAGE_SOURCE.contains("flex-1"),
            "content region should flex to fill"
        );
        assert!(
            PAGE_SOURCE.contains("min-h-0"),
            "content region should allow flex shrink"
        );
        assert!(
            PAGE_SOURCE.contains("overflow-y-scroll"),
            "content region should scroll independently"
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
            PAGE_SOURCE.contains("v-model"),
            "page should keep search binding"
        );
        assert!(
            PAGE_SOURCE.contains("setStatus"),
            "page should keep status action"
        );
        assert!(PAGE_SOURCE.contains("table"), "page should keep table");
        assert!(
            PAGE_SOURCE.contains("caption"),
            "page should keep table caption"
        );
        assert!(
            PAGE_SOURCE.contains("colspan"),
            "page should keep table colspan"
        );
        assert!(
            PAGE_SOURCE.contains(r#"type="date""#),
            "page should demonstrate date picker syntax"
        );
        assert!(
            PAGE_SOURCE.contains(r#"type="time""#),
            "page should demonstrate time picker syntax"
        );
        assert!(
            !PAGE_SOURCE.contains("datetime-local"),
            "page must not use unsupported datetime-local"
        );
        assert!(
            PAGE_SOURCE.contains(r#"name="trip-date""#),
            "date picker should carry a form name"
        );
        assert!(
            PAGE_SOURCE.contains(r#"name="trip-time""#),
            "time picker should carry a form name"
        );
        assert!(
            PAGE_SOURCE.contains(r#"v-model="ui.trip_date""#),
            "date picker should bind trip date"
        );
        assert!(
            PAGE_SOURCE.contains(r#"v-model="ui.trip_time""#),
            "time picker should bind trip time"
        );
        assert!(
            PAGE_SOURCE.contains(r#"min="2024-01-01""#),
            "date picker should declare min bound"
        );
        assert!(
            PAGE_SOURCE.contains(r#"max="2024-12-31""#),
            "date picker should declare max bound"
        );
        assert!(
            PAGE_SOURCE.contains(r#"min="08:00""#),
            "time picker should declare min bound"
        );
        assert!(
            PAGE_SOURCE.contains(r#"max="18:00""#),
            "time picker should declare max bound"
        );
        assert!(
            PAGE_SOURCE.contains(r#"step="900""#),
            "time picker should declare step"
        );
        assert!(
            PAGE_SOURCE.contains(r#"value="2024-06-01""#),
            "page should demonstrate static picker value"
        );
        assert!(
            PAGE_SOURCE.contains("disabled"),
            "page should demonstrate disabled picker"
        );
        for tag in ["<header", "<footer"] {
            let start = PAGE_SOURCE.find(tag).expect("shell tag should exist");
            let end = PAGE_SOURCE[start..]
                .find('>')
                .expect("shell tag should close");
            let opening = &PAGE_SOURCE[start..start + end];
            assert!(
                !opening.contains("rounded-panel"),
                "shell tag {tag} should not use panel card style"
            );
        }
    }
}

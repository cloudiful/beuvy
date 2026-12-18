#[allow(dead_code)]
mod support;

use beuvy::{game_ui::GameUiPlugin, *};
use bevy::prelude::*;

fn install_actions() {
    set_action_resolver(|name| {
        let action_id = match name {
            "toggleHints" => "toggleHints",
            "listView" => "listView",
            "gridView" => "gridView",
            "openReset" => "openReset",
            "closeReset" => "closeReset",
            "resetKit" => "resetKit",
            "equip" => "equip",
            "cancelDrag" => "cancelDrag",
            "cast" => "cast",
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
    app.insert_resource(BeuvyStyleSource::file(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/component_gallery.css"
    )))
    .insert_resource(ComponentTheme {
        accent: Color::srgb_u8(79, 70, 202),
        ..default()
    });
    support::add_demo_plugins(&mut app, "Beuvy · Component gallery")
        .add_plugins(GameUiPlugin)
        .add_systems(PreStartup, setup)
        .add_systems(PreUpdate, update_kit);
    support::gallery::install(&mut app);
    app.run();
}

fn inventory() -> UiValue {
    let names = [
        "Health potion",
        "Mana crystal",
        "Iron ore",
        "Moon herb",
        "Silk thread",
        "Travel rations",
        "Ice shard",
        "Silver dust",
    ];
    UiValue::list((1..=10_000).map(|id: i32| {
        UiValue::object([
            ("id", UiValue::from(id)),
            (
                "name",
                UiValue::from(names[(id as usize - 1) % names.len()]),
            ),
            ("code", UiValue::from(format!("#{id:05}"))),
            (
                "quantity",
                UiValue::from(format!("× {}", 1 + (id * 17) % 48)),
            ),
        ])
    }))
}

fn page(registry: &NativeRegistry, tsx: bool) -> DeclarativeUiAsset {
    if tsx {
        registry.parse_tsx(include_str!("component_gallery.tsx"))
    } else {
        registry.parse_vue(include_str!("component_gallery.vue"))
    }
    .unwrap()
}

fn setup(mut commands: Commands, registry: Res<NativeRegistry>, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        assets.load(support::FONT_ASSET_PATH),
    ));
    let page = page(&registry, std::env::args().any(|arg| arg == "--tsx"));
    let context =
        DeclarativeUiBuildContext::default().with_root(UiValue::object([("items", inventory())]));
    commands
        .spawn(Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        })
        .with_children(|parent| {
            spawn_declarative_ui_tree_collect_slots(parent, &page, context);
        });
}

#[derive(Default)]
struct Kit {
    grid: bool,
    quiet: bool,
    dialog: bool,
    equipped: bool,
    cooldown: f32,
    notice: String,
}

fn update_kit(
    time: Res<Time>,
    mut kit: Local<Kit>,
    mut actions: MessageReader<DeclarativeActionMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
) {
    kit.cooldown = (kit.cooldown - time.delta_secs()).max(0.);
    for action in actions.read() {
        match action.action_id.as_str() {
            "toggleHints" => kit.quiet = !kit.quiet,
            "listView" => kit.grid = false,
            "gridView" => kit.grid = true,
            "openReset" => kit.dialog = true,
            "closeReset" => kit.dialog = false,
            "resetKit" => {
                *kit = Kit {
                    notice: "Loadout restored".into(),
                    ..default()
                }
            }
            "equip" => {
                kit.equipped = true;
                kit.notice = "Potion equipped".into();
            }
            "cancelDrag" => kit.notice = "Drag cancelled".into(),
            "cast" if kit.cooldown == 0. => {
                kit.cooldown = 5.;
                kit.notice = "Shield activated".into();
            }
            _ => (),
        }
    }
    values.set("grid", kit.grid);
    values.set("list", !kit.grid);
    values.set("hints", !kit.quiet);
    values.set("dialog", kit.dialog);
    values.set("equipped", kit.equipped);
    values.set(
        "target",
        if kit.equipped {
            "HP equipped"
        } else {
            "Drop here"
        },
    );
    values.set("remaining", kit.cooldown);
    values.set("locked", kit.cooldown > 0.);
    values.set(
        "notice",
        if kit.notice.is_empty() {
            "Inventory ready"
        } else {
            &kit.notice
        },
    );
}

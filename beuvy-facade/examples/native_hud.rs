#[allow(dead_code)]
mod support;

use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeUiRuntimeValues, FontResource,
    NativeComponentSpec, NativeProp, NativePropKind, NativeProps, NativeRegistry, NativeSlot,
    NativeUiAppExt, NativeUiComponent, NativeUiEvent, game_ui::GameUiPlugin, set_action_resolver,
    spawn_declarative_ui_tree_collect_slots,
};
use bevy::prelude::*;

#[derive(Component)]
struct HudPanel(Color);

impl NativeUiComponent for HudPanel {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "HudPanel",
        props: &[NativeProp {
            name: "variant",
            kind: NativePropKind::Enum(&["plain", "frost"]),
            required: false,
            default: Some("plain"),
        }],
        events: &["toggle"],
        slots: &["header", "default"],
    };

    fn from_props(props: &NativeProps) -> Self {
        Self(match props.string("variant") {
            Some("frost") => Color::srgb_u8(36, 67, 87),
            _ => Color::srgb_u8(18, 30, 49),
        })
    }
}

fn style_panels(mut commands: Commands, panels: Query<(Entity, &HudPanel), Changed<HudPanel>>) {
    for (entity, panel) in &panels {
        commands.entity(entity).insert(BackgroundColor(panel.0));
    }
}

fn click_header(
    event: On<PointerClick>,
    parents: Query<&ChildOf>,
    slots: Query<(&NativeSlot, &ChildOf)>,
    panels: Query<(), With<HudPanel>>,
    mut events: MessageWriter<NativeUiEvent>,
) {
    if event.button != PointerButton::Primary || event.original_event_target() != event.entity {
        return;
    }
    let mut path = std::iter::once(event.entity).chain(parents.iter_ancestors(event.entity));
    if let Some((NativeSlot("header"), parent)) = path.find_map(|id| slots.get(id).ok())
        && panels.contains(parent.parent())
    {
        events.write(NativeUiEvent {
            entity: parent.parent(),
            name: "toggle",
        });
    }
}

fn main() {
    set_action_resolver(|name| {
        (name == "toggleTone").then(|| DeclarativeActionSpec {
            action_id: "hud.toggle",
            param_names: vec![],
        })
    });
    let mut app = App::new();
    support::add_demo_plugins(&mut app, "Beuvy · Native HUD")
        .add_plugins(GameUiPlugin)
        .register_ui_component::<HudPanel>()
        .add_observer(click_header)
        .add_systems(PostUpdate, style_panels)
        .add_systems(PreStartup, setup)
        .add_systems(PreUpdate, update_values);
    support::gallery::install(&mut app);
    app.run();
}

fn setup(mut commands: Commands, registry: Res<NativeRegistry>, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        assets.load(support::FONT_ASSET_PATH),
    ));
    let vue = registry.parse_vue(include_str!("native_hud.vue")).unwrap();
    let tsx = registry.parse_tsx(include_str!("native_hud.tsx")).unwrap();
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(24.0),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(7, 14, 28)),
        ))
        .with_children(|parent| {
            for page in [vue, tsx] {
                spawn_declarative_ui_tree_collect_slots(parent, &page, default());
            }
        });
}

fn update_values(
    time: Res<Time>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    mut actions: MessageReader<DeclarativeActionMessage>,
    mut frost: Local<bool>,
) {
    for action in actions.read() {
        if action.action_id == "hud.toggle" {
            *frost = !*frost;
        }
    }
    values.set("tone", if *frost { "frost" } else { "plain" });
    let elapsed = time.elapsed_secs();
    let health = 60.0 + 30.0 * elapsed.sin();
    let remaining = 5.0 - elapsed % 5.0;
    let charge = (elapsed % 8.0) * 12.5;
    values.set("health", health);
    values.set("remaining", remaining);
    values.set("charge", charge);
    values.set("healthLabel", format!("{health:.0} / 100"));
    values.set("cooldownLabel", format!("{remaining:.1} s"));
    values.set("chargeLabel", format!("{charge:.0}%"));
}

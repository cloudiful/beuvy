//! Shared bootstrap for the declarative demo and the visual smoke runner.
//!
//! Both `declarative_vue` and `visual_picker` start the same real app: the
//! same window size, plugin order, font, action resolver, page source, root
//! props, and runtime seeds. Visual scenarios must reuse these helpers
//! instead of duplicating setup.

use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeUiBuildContext,
    DeclarativeUiPlugin, DeclarativeUiRuntimeValues, FontResource, PickerPlugin, UiKitPlugin,
    UiValue, parse_declarative_ui_asset, set_action_resolver,
    spawn_declarative_ui_tree_collect_slots,
};
use bevy::prelude::*;
use bevy::window::WindowLevel;

/// Fixed native viewport shared by the demo and visual runs.
pub const VIEWPORT_WIDTH: u32 = 1280;
/// Fixed native viewport height shared by the demo and visual runs.
pub const VIEWPORT_HEIGHT: u32 = 860;
/// Window title for the interactive demo.
#[allow(dead_code)]
pub const DEMO_WINDOW_TITLE: &str = "beuvy declarative example";
/// Bundled CJK font used by both the demo and visual runs.
pub const FONT_ASSET_PATH: &str = "fonts/NotoSansCJKsc-Regular.otf";

/// Deterministic page fixture shared by the demo and visual runs.
pub fn page_source() -> &'static str {
    include_str!("../declarative_vue_page.vue")
}

/// Install the demo `setStatus` action resolver used by the page.
pub fn install_demo_action_resolver() {
    set_action_resolver(|name| match name {
        "setStatus" => Some(DeclarativeActionSpec {
            action_id: "demo.set_status",
            param_names: vec!["status"],
        }),
        _ => None,
    });
}

/// Root props (`title`, `subtitle`, `items`) for the demo page.
pub fn demo_root_context() -> DeclarativeUiBuildContext {
    DeclarativeUiBuildContext::default().with_root(UiValue::object([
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
    ]))
}

/// Window plugin with the shared fixed viewport.
pub fn demo_window_plugin(title: &str) -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            title: title.to_string(),
            resolution: (VIEWPORT_WIDTH, VIEWPORT_HEIGHT).into(),
            ..default()
        }),
        ..default()
    }
}

/// Creation-time window for the visual smoke runner.
///
/// Requests a visible surface that prefers to stay out of the way
/// (`focused: false` plus `AlwaysOnBottom`) so the native `Screenshot` API
/// keeps rendering. This is only a hint, not a guarantee: on macOS a raw
/// executable launch still activates, steals focus, and captures blank
/// frames, which is why `main` refuses raw macOS launches. macOS runs must
/// go through the bundled `LSUIElement` app (`run_macos.sh` + `open -g`);
/// Windows honors the hint, while X11/Wayland/iOS/Android treat it as
/// best-effort or ignore it. `visible` stays `true` on purpose:
/// `visible: false` would hide the surface instead of just avoiding
/// activation and risks blank screenshot output.
pub fn visual_window(title: &str) -> Window {
    Window {
        title: title.to_string(),
        resolution: (VIEWPORT_WIDTH, VIEWPORT_HEIGHT).into(),
        focused: false,
        window_level: WindowLevel::AlwaysOnBottom,
        visible: true,
        ..default()
    }
}

/// Window plugin for the visual smoke runner (safe by default).
pub fn visual_window_plugin(title: &str) -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(visual_window(title)),
        ..default()
    }
}

/// Bounded one-line report of what the visual window policy can promise.
///
/// `focused: false` cannot unfocus after creation and is not a macOS
/// guarantee: raw executable launches still activate, so macOS requires
/// the bundled `LSUIElement` app via `run_macos.sh` + `open -g` (raw
/// launches are refused). Supported on Windows; `WindowLevel` is
/// unsupported on Wayland/iOS/Android/Web, where the hint is best-effort.
/// Callers must not claim universal non-activation.
pub fn describe_visual_window_policy() -> &'static str {
    "visual window: creation-time focused=false + AlwaysOnBottom, visible=true for Screenshot; not a macOS guarantee (raw launches refused, macOS requires bundled LSUIElement via run_macos.sh + open -g); supported on Windows, best-effort on X11/Wayland (winit with_active/level unsupported there)"
}

/// Add the shared plugin stack in the required order.
pub fn add_demo_plugins<'a>(app: &'a mut App, title: &str) -> &'a mut App {
    app.insert_resource(DeclarativeUiRuntimeValues::default())
        .add_plugins(DefaultPlugins.set(demo_window_plugin(title)))
        .add_plugins(UiKitPlugin)
        .add_plugins(PickerPlugin)
        .add_plugins(DeclarativeUiPlugin::default())
}

/// Add the shared plugin stack with the non-activating visual window.
///
/// Separate from [`add_demo_plugins`] so the ordinary demo keeps its
/// default visible/focused behavior; the visual runner has no flag that
/// could accidentally fall back to the normal window.
pub fn add_visual_plugins<'a>(app: &'a mut App, title: &str) -> &'a mut App {
    app.insert_resource(DeclarativeUiRuntimeValues::default())
        .add_plugins(DefaultPlugins.set(visual_window_plugin(title)))
        .add_plugins(UiKitPlugin)
        .add_plugins(PickerPlugin)
        .add_plugins(DeclarativeUiPlugin::default())
}

/// Register the shared startup/update systems.
pub fn add_demo_systems(app: &mut App) -> &mut App {
    app.add_systems(Startup, setup_demo_ui)
        .add_systems(Startup, seed_demo_runtime_values)
        .add_systems(Update, handle_demo_actions)
}

/// Configure an app exactly like the interactive demo.
pub fn configure_demo_app<'a>(app: &'a mut App, title: &str) -> &'a mut App {
    add_demo_plugins(app, title);
    add_demo_systems(app);
    app
}

/// Configure an app like the demo but with the non-activating visual window.
///
/// Same viewport, plugin order, and systems as [`configure_demo_app`];
/// only the primary-window creation policy differs.
pub fn configure_visual_app<'a>(app: &'a mut App, title: &str) -> &'a mut App {
    add_visual_plugins(app, title);
    add_demo_systems(app);
    app
}

/// Spawn camera, font, and the declarative page tree.
pub fn setup_demo_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        asset_server.load(FONT_ASSET_PATH),
    ));

    let asset = parse_declarative_ui_asset(page_source()).expect("page should parse");
    let root_context = demo_root_context();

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

/// Seed the runtime values bound by the page (`ui.search`, pickers, status).
pub fn seed_demo_runtime_values(mut values: ResMut<DeclarativeUiRuntimeValues>) {
    values.set("ui.search", "");
    values.set("ui.status", "Ready");
    values.set("ui.trip_date", "2024-05-06");
    values.set("ui.trip_time", "09:30");
}

/// Apply `demo.set_status` actions dispatched by the page.
pub fn handle_demo_actions(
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

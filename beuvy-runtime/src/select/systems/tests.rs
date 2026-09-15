use super::sync_select_semantics;
use crate::button::ButtonLabel;
use crate::popup::{PopupPanel, sync_popup_panel_placement};
use crate::select::model::{Select, SelectOptionState, SelectPanel, SelectTrigger};
use bevy::prelude::*;
use bevy::ui::Val::{Auto, Px};
use bevy::window::PrimaryWindow;
use bevy_localization::{
    LocaleSource, Localization, LocalizationDefinition, TextKey, register_definition,
};

fn computed_node(width: f32, height: f32) -> ComputedNode {
    ComputedNode {
        size: Vec2::new(width, height),
        inverse_scale_factor: 1.0,
        ..default()
    }
}

fn spawn_open_select(app: &mut App, trigger_y: f32) -> Entity {
    let root = app
        .world_mut()
        .spawn((
            Node {
                overflow: Overflow::scroll_y(),
                ..default()
            },
            computed_node(300.0, 300.0),
            UiGlobalTransform::default(),
        ))
        .id();
    let select = app.world_mut().spawn_empty().id();
    let trigger = app
        .world_mut()
        .spawn((
            SelectTrigger { select },
            computed_node(160.0, 32.0),
            UiGlobalTransform::from_translation(Vec2::new(0.0, trigger_y)),
        ))
        .id();
    let panel = app
        .world_mut()
        .spawn((
            SelectPanel,
            PopupPanel::new(trigger),
            Node {
                display: Display::Flex,
                max_height: Px(360.0),
                ..default()
            },
            computed_node(160.0, 120.0),
            ScrollPosition::default(),
        ))
        .id();

    app.world_mut().entity_mut(root).add_child(select);
    app.world_mut()
        .entity_mut(select)
        .add_children(&[trigger, panel]);
    app.world_mut().entity_mut(select).insert(Select {
        name: "select".to_string(),
        value: "a".to_string(),
        initial_value: "a".to_string(),
        options: Vec::new(),
        panel,
        trigger,
        chevron_glyph: Entity::PLACEHOLDER,
        open: true,
        disabled: false,
    });

    panel
}

#[test]
fn select_panel_flips_above_when_bottom_space_is_tight() {
    let mut app = App::new();
    app.add_systems(Update, sync_popup_panel_placement);
    let panel = spawn_open_select(&mut app, 130.0);

    app.update();

    let node = app.world().entity(panel).get::<Node>().expect("panel node");
    assert_eq!(node.left, Px(70.0));
    assert_eq!(node.top, Px(138.0));
    assert_eq!(node.bottom, Auto);
    assert_eq!(node.min_width, Px(160.0));
    assert_eq!(node.margin.bottom, Px(0.0));
    assert_eq!(node.max_height, Px(258.0));
    assert_eq!(node.overflow, Overflow::scroll_y());
}

#[test]
fn select_panel_opens_below_when_bottom_space_is_available() {
    let mut app = App::new();
    app.add_systems(Update, sync_popup_panel_placement);
    let panel = spawn_open_select(&mut app, 0.0);

    app.update();

    let node = app.world().entity(panel).get::<Node>().expect("panel node");
    assert_eq!(node.left, Px(70.0));
    assert_eq!(node.top, Px(172.0));
    assert_eq!(node.bottom, Auto);
    assert_eq!(node.min_width, Px(160.0));
    assert_eq!(node.margin.top, Px(0.0));
    assert_eq!(node.max_height, Px(128.0));
    assert_eq!(node.overflow, Overflow::scroll_y());
}

#[test]
fn select_panel_uses_window_space_without_clip_ancestor() {
    let mut app = App::new();
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            resolution: (800, 600).into(),
            ..default()
        },
    ));
    app.add_systems(Update, sync_popup_panel_placement);

    let select = app.world_mut().spawn_empty().id();
    let trigger = app
        .world_mut()
        .spawn((
            SelectTrigger { select },
            computed_node(160.0, 32.0),
            UiGlobalTransform::from_translation(Vec2::new(400.0, 100.0)),
        ))
        .id();
    let panel = app
        .world_mut()
        .spawn((
            SelectPanel,
            PopupPanel::new(trigger),
            Node {
                display: Display::Flex,
                max_height: Px(360.0),
                ..default()
            },
            computed_node(160.0, 120.0),
            ScrollPosition::default(),
        ))
        .id();

    app.world_mut()
        .entity_mut(select)
        .add_children(&[trigger, panel]);
    app.world_mut().entity_mut(select).insert(Select {
        name: "select".to_string(),
        value: "a".to_string(),
        initial_value: "a".to_string(),
        options: Vec::new(),
        panel,
        trigger,
        chevron_glyph: Entity::PLACEHOLDER,
        open: true,
        disabled: false,
    });

    app.update();

    let node = app.world().entity(panel).get::<Node>().expect("panel node");
    assert_eq!(node.left, Px(320.0));
    assert_eq!(node.top, Px(122.0));
    assert_eq!(node.bottom, Auto);
    assert_eq!(node.min_width, Px(160.0));
    assert_eq!(node.margin.top, Px(0.0));
    assert!(matches!(node.max_height, Px(value) if value > 48.0));
    assert_eq!(node.overflow, Overflow::scroll_y());
}

#[test]
fn select_panel_skips_hidden_display_without_side_effects() {
    let mut app = App::new();
    app.add_systems(Update, sync_popup_panel_placement);
    let panel = spawn_open_select(&mut app, 0.0);
    app.world_mut()
        .get_mut::<Node>(panel)
        .expect("panel node")
        .display = Display::None;
    let before = app.world().get::<Node>(panel).expect("panel node").clone();
    app.update();
    let after = app.world().get::<Node>(panel).expect("panel node");
    assert_eq!(&before, after);
    // Opening again (owner sets display) lets the shared placement run.
    app.world_mut()
        .get_mut::<Node>(panel)
        .expect("panel node")
        .display = Display::Flex;
    app.update();
    let node = app.world().get::<Node>(panel).expect("panel node");
    assert_eq!(node.left, Px(70.0));
    assert_eq!(node.top, Px(172.0));
}

#[test]
fn select_panel_placement_preserves_scroll_position() {
    let mut app = App::new();
    app.add_systems(Update, sync_popup_panel_placement);
    let panel = spawn_open_select(&mut app, 0.0);
    app.world_mut()
        .entity_mut(panel)
        .insert(ScrollPosition(Vec2::new(0.0, 24.0)));
    app.update();
    assert_eq!(
        app.world().get::<ScrollPosition>(panel).expect("scroll").0,
        Vec2::new(0.0, 24.0),
        "placement must not reset ScrollPosition"
    );
}

static TRIGGER_TEST_KEYS: &[TextKey] = &[
    TextKey::new("common.locale_name.en"),
    TextKey::new("common.locale_name.zh"),
];
static TRIGGER_TEST_SOURCES: &[LocaleSource] = &[
    LocaleSource {
        locale: "en",
        namespace: "common",
        contents: "[locale_name]\nen = \"English\"\nzh = \"Chinese\"\n",
    },
    LocaleSource {
        locale: "zh",
        namespace: "common",
        contents: "[locale_name]\nen = \"英语\"\nzh = \"中文\"\n",
    },
];
static TRIGGER_TEST_DEFINITION: LocalizationDefinition = LocalizationDefinition {
    fallback_locale: "en",
    locales: &["en", "zh"],
    sources: TRIGGER_TEST_SOURCES,
    keys: TRIGGER_TEST_KEYS,
};

#[test]
fn select_trigger_fills_localized_label_when_button_label_arrives_late() {
    register_definition(&TRIGGER_TEST_DEFINITION);
    let localization =
        Localization::from_definition(&TRIGGER_TEST_DEFINITION).expect("test locales load");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(localization)
        .add_systems(Update, sync_select_semantics);

    let select_entity = app.world_mut().spawn_empty().id();
    let trigger = app
        .world_mut()
        .spawn(SelectTrigger {
            select: select_entity,
        })
        .id();
    let trigger_label = app.world_mut().spawn(Text::new("")).id();
    let option_label = app.world_mut().spawn(Text::new("")).id();
    let option_entity = app
        .world_mut()
        .spawn(ButtonLabel {
            entity: option_label,
        })
        .id();
    let panel = app.world_mut().spawn((SelectPanel, Node::default())).id();
    app.world_mut().entity_mut(select_entity).insert(Select {
        name: "language".to_string(),
        value: "en".to_string(),
        initial_value: "en".to_string(),
        options: vec![SelectOptionState {
            entity: option_entity,
            value: "en".to_string(),
            text: String::new(),
            localized_text: Some(TextKey::new("common.locale_name.en")),
            localized_text_format: None,
            disabled: false,
        }],
        panel,
        trigger,
        chevron_glyph: Entity::PLACEHOLDER,
        open: false,
        disabled: false,
    });

    // First frame: trigger has no ButtonLabel yet, label cannot be filled.
    app.update();
    assert!(
        app.world().get::<ButtonLabel>(trigger).is_none(),
        "trigger starts without ButtonLabel to reproduce the race"
    );

    // Late arrival of ButtonLabel (add_button runs after add_select).
    app.world_mut().clear_trackers();
    app.world_mut().entity_mut(trigger).insert(ButtonLabel {
        entity: trigger_label,
    });
    app.update();

    let text = app
        .world()
        .get::<Text>(trigger_label)
        .expect("trigger label text");
    assert_eq!(
        text.0.as_str(),
        "English",
        "late ButtonLabel must still get the localized trigger text"
    );
}

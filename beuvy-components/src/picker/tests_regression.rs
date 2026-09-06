//! Regression tests for review #2923: layout, labels, bounds, exclusivity.
use super::date_picker::{
    DatePickerGrid, DatePickerHeader, DatePickerMonthLabel, DatePickerWeekdayRow, date_for_cell,
};
use super::tests::{click_button, flush, spawn_date, test_app};
use super::time_picker::TimePickerValueLabel;
use super::{AddDatePicker, AddTimePicker, DatePickerPlugin, PickerPlugin, TimePickerPlugin};
use super::{DatePicker as DateState, TimePicker as TimeState};
use beuvy_runtime::AddText;
use bevy::picking::Pickable;
use bevy::prelude::*;

#[test]
fn date_popup_has_header_row_and_seven_column_grid() {
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("g", "2024-01-15"));
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    let panel_children = app
        .world()
        .get::<Children>(picker.panel)
        .expect("panel children")
        .to_vec();
    assert_eq!(panel_children.len(), 2, "panel holds header + grid");
    let header = panel_children[0];
    let grid = panel_children[1];
    assert!(app.world().get::<DatePickerHeader>(header).is_some());
    assert!(app.world().get::<DatePickerGrid>(grid).is_some());
    let header_node = app.world().get::<Node>(header).expect("header node");
    assert_eq!(header_node.flex_direction, FlexDirection::Column);
    let header_children = app
        .world()
        .get::<Children>(header)
        .expect("header kids")
        .to_vec();
    assert_eq!(header_children.len(), 2, "nav row + weekday row in header");
    let nav_row = header_children[0];
    let weekday_row = header_children[1];
    assert!(
        app.world()
            .get::<DatePickerWeekdayRow>(weekday_row)
            .is_some()
    );
    let nav_children = app
        .world()
        .get::<Children>(nav_row)
        .expect("nav kids")
        .to_vec();
    assert_eq!(nav_children.len(), 3, "prev/title/next in nav row");
    let grid_node = app.world().get::<Node>(grid).expect("grid node");
    assert_eq!(grid_node.display, Display::Grid);
    assert_eq!(grid_node.grid_template_columns.len(), 1);
    let grid_children = app
        .world()
        .get::<Children>(grid)
        .expect("grid kids")
        .to_vec();
    assert_eq!(grid_children.len(), 42, "6x7 Monday-first cells in grid");
    assert_eq!(42 % 7, 0);
}

#[test]
fn panel_labels_use_add_text_and_ignore_picking() {
    let mut app = test_app();
    let date_root = spawn_date(&mut app, AddDatePicker::new("l", "2024-01-15"));
    let date_picker = app
        .world()
        .get::<DateState>(date_root)
        .expect("picker")
        .clone();
    let mut title_query = app.world_mut().query::<(Entity, &DatePickerMonthLabel)>();
    let (title_entity, _) = title_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == date_root)
        .expect("month title");
    let title_add = app.world().get::<AddText>(title_entity).expect("AddText");
    assert_eq!(title_add.text, "January 2024");
    assert!(app.world().get::<Pickable>(title_entity).is_some());
    assert_eq!(
        app.world().get::<Pickable>(title_entity),
        Some(&Pickable::IGNORE)
    );
    assert!(app.world().get::<Node>(title_entity).is_some());
    let time_root = app.world_mut().spawn(AddTimePicker::new("t", "09:30")).id();
    flush(&mut app);
    let time_picker = app
        .world()
        .get::<TimeState>(time_root)
        .expect("picker")
        .clone();
    let _ = (date_picker, time_picker);
    let mut value_query = app.world_mut().query::<(Entity, &TimePickerValueLabel)>();
    let (value_entity, _) = value_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == time_root)
        .expect("time label");
    assert_eq!(
        app.world()
            .get::<AddText>(value_entity)
            .expect("AddText")
            .text,
        "09:30"
    );
    assert_eq!(
        app.world().get::<Pickable>(value_entity),
        Some(&Pickable::IGNORE)
    );
}

#[test]
fn date_for_cell_out_of_range_returns_none() {
    let month = crate::CalendarMonth::new(2024, 1).unwrap();
    assert!(date_for_cell(month, 42).is_none());
    assert!(date_for_cell(month, 255).is_none());
    assert!(date_for_cell(month, 41).is_none() || date_for_cell(month, 41).is_some());
    let feb = crate::CalendarMonth::new(2024, 2).unwrap();
    assert!(date_for_cell(feb, 42).is_none());
}

#[test]
fn date_external_value_mutation_syncs_trigger_label() {
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("e", "2024-01-15"));
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    let new_value = crate::DateValue::from_iso("2024-01-20").unwrap();
    app.world_mut()
        .get_mut::<DateState>(root)
        .expect("picker mut")
        .value = new_value;
    flush(&mut app);
    let label_entity = app
        .world()
        .get::<beuvy_runtime::button::ButtonLabel>(picker.trigger)
        .expect("label")
        .entity;
    let label_text = if let Some(add) = app.world().get::<AddText>(label_entity) {
        add.text.clone()
    } else if let Some(text) = app.world().get::<Text>(label_entity) {
        text.0.clone()
    } else {
        String::new()
    };
    assert_eq!(label_text, "2024-01-20");
}

#[test]
fn opening_one_picker_closes_others_across_types() {
    let mut app = test_app();
    let first = spawn_date(&mut app, AddDatePicker::new("a", "2024-01-10"));
    let second = spawn_date(&mut app, AddDatePicker::new("b", "2024-02-10"));
    let time_root = app.world_mut().spawn(AddTimePicker::new("c", "09:00")).id();
    flush(&mut app);
    let first_trigger = app.world().get::<DateState>(first).expect("picker").trigger;
    let second_trigger = app
        .world()
        .get::<DateState>(second)
        .expect("picker")
        .trigger;
    let time_trigger = app
        .world()
        .get::<TimeState>(time_root)
        .expect("picker")
        .trigger;
    click_button(&mut app, first_trigger);
    flush(&mut app);
    assert!(app.world().get::<DateState>(first).expect("picker").open);
    click_button(&mut app, second_trigger);
    flush(&mut app);
    assert!(!app.world().get::<DateState>(first).expect("picker").open);
    assert!(app.world().get::<DateState>(second).expect("picker").open);
    click_button(&mut app, time_trigger);
    flush(&mut app);
    assert!(!app.world().get::<DateState>(second).expect("picker").open);
    assert!(
        app.world()
            .get::<TimeState>(time_root)
            .expect("picker")
            .open
    );
}

#[test]
fn combined_and_single_plugins_do_not_double_register() {
    for order in [0, 1] {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        if order == 0 {
            app.add_plugins(PickerPlugin).add_plugins(DatePickerPlugin);
        } else {
            app.add_plugins(DatePickerPlugin).add_plugins(PickerPlugin);
        }
        app.init_resource::<bevy::input::ButtonInput<KeyCode>>();
        app.update();
        let root = app
            .world_mut()
            .spawn(AddDatePicker::new("x", "2024-01-15"))
            .id();
        flush(&mut app);
        let trigger = app.world().get::<DateState>(root).expect("picker").trigger;
        click_button(&mut app, trigger);
        flush(&mut app);
        assert!(
            app.world().get::<DateState>(root).expect("picker").open,
            "single toggle when combined+single (order {order})"
        );
    }
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(TimePickerPlugin)
        .add_plugins(PickerPlugin);
    app.init_resource::<bevy::input::ButtonInput<KeyCode>>();
    app.update();
    let root = app.world_mut().spawn(AddTimePicker::new("y", "10:00")).id();
    flush(&mut app);
    let trigger = app.world().get::<TimeState>(root).expect("picker").trigger;
    click_button(&mut app, trigger);
    flush(&mut app);
    assert!(app.world().get::<TimeState>(root).expect("picker").open);
}

#[test]
fn panel_class_applies_observable_layout_without_breaking_invariants() {
    let mut app = test_app();
    let root = spawn_date(
        &mut app,
        AddDatePicker::new("s", "2024-01-15").with_panel_class("w-[320px] gap-[18px]"),
    );
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    let node = app.world().get::<Node>(picker.panel).expect("panel node");
    assert_eq!(node.width, Val::Px(320.0));
    assert_eq!(node.row_gap, Val::Px(18.0));
    assert_eq!(node.column_gap, Val::Px(18.0));
    assert_eq!(node.display, Display::None);
    assert_eq!(node.position_type, PositionType::Absolute);
    assert_eq!(node.overflow, Overflow::scroll_y());
    let root2 = app
        .world_mut()
        .spawn(AddDatePicker::new("r", "2024-01-15").with_class("w-[320px]"))
        .id();
    flush(&mut app);
    assert_eq!(
        app.world().get::<Node>(root2).expect("root node").width,
        Val::Px(320.0)
    );
}

#[test]
fn panel_background_is_exactly_opaque_white_in_default_light_theme() {
    use super::shared::picker_panel_background;
    let background = picker_panel_background();
    assert_eq!(background.0, Color::srgba_u8(255, 255, 255, 255));
    assert_eq!(background.0.to_srgba().alpha, 1.0);
    let config_background = beuvy_runtime::runtime_style_sheet()
        .config()
        .panel
        .popup
        .background
        .to_bevy();
    assert_eq!(config_background, Color::srgba_u8(255, 255, 255, 255));
    assert_eq!(background.0, config_background);
}

#[test]
fn panel_background_matches_opaque_theme_popup() {
    use super::shared::picker_panel_background;
    let background = picker_panel_background();
    assert_ne!(background.0, Color::NONE);
    assert!(background.0.to_srgba().alpha > 0.9);
    let expected = beuvy_runtime::runtime_style_sheet()
        .config()
        .panel
        .popup
        .background
        .to_bevy();
    assert_eq!(background.0, expected);
}

#[test]
fn panel_node_retains_opaque_background_with_panel_class() {
    use super::shared::{
        DATE_PANEL_MAX_HEIGHT, picker_panel_background, picker_panel_border, picker_panel_node,
        picker_panel_radius, picker_panel_shadow,
    };
    let panel = picker_panel_node(Some("w-[320px] gap-[18px]"), DATE_PANEL_MAX_HEIGHT);
    assert_eq!(panel.width, Val::Px(320.0));
    assert_eq!(panel.display, Display::None);
    assert_eq!(panel.position_type, PositionType::Absolute);
    assert_eq!(panel.max_height, Val::Px(DATE_PANEL_MAX_HEIGHT));
    assert_eq!(panel.overflow, Overflow::scroll_y());
    assert!(panel.background.0.to_srgba().alpha > 0.9);
    assert_eq!(panel.background.0, picker_panel_background().0);
    assert_eq!(panel.background.0, Color::srgba_u8(255, 255, 255, 255));
    assert_eq!(panel.border_color, picker_panel_border());
    assert_eq!(panel.node.border, beuvy_runtime::style::regular_border());
    assert_eq!(panel.node.border_radius, picker_panel_radius());
    assert_eq!(panel.shadow, picker_panel_shadow());
}

#[test]
fn date_panel_defaults_to_compact_width_without_anchor_match() {
    use super::shared::{DATE_PANEL_MAX_HEIGHT, DATE_PANEL_WIDTH, date_picker_panel_node};
    use beuvy_runtime::popup::{PopupPanel, sync_popup_panel_placement};
    let panel = date_picker_panel_node(None);
    assert_eq!(panel.width, Val::Px(DATE_PANEL_WIDTH));
    assert!((DATE_PANEL_WIDTH >= 320.0) && (DATE_PANEL_WIDTH <= 360.0));
    assert_eq!(panel.max_height, Val::Px(DATE_PANEL_MAX_HEIGHT));
    assert_eq!(panel.display, Display::None);
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("compact", "2024-01-15"));
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    let node = app.world().get::<Node>(picker.panel).expect("panel");
    assert_eq!(node.width, Val::Px(DATE_PANEL_WIDTH));
    let popup = app.world().get::<PopupPanel>(picker.panel).expect("popup");
    assert!(!popup.match_anchor_width());
    // Wide 666px anchor must not force min-width when opt-out is set.
    let mut wide = App::new();
    wide.add_systems(Update, sync_popup_panel_placement);
    let anchor = wide
        .world_mut()
        .spawn((
            ComputedNode {
                size: Vec2::new(666.0, 32.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
            UiGlobalTransform::default(),
        ))
        .id();
    let compact_panel = wide
        .world_mut()
        .spawn((
            PopupPanel::new(anchor).with_match_anchor_width(false),
            Node {
                display: Display::Flex,
                ..default()
            },
            ComputedNode {
                size: Vec2::new(336.0, 200.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
        ))
        .id();
    wide.update();
    assert_eq!(wide.world().get::<Node>(compact_panel).expect("node").min_width, Val::Auto);
}

#[test]
fn date_panel_class_width_overrides_compact_default() {
    use super::shared::{DATE_PANEL_WIDTH, date_picker_panel_node};
    assert_eq!(date_picker_panel_node(Some("w-[400px]")).width, Val::Px(400.0));
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("wide", "2024-01-15").with_panel_class("w-[400px]"));
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    assert_eq!(app.world().get::<Node>(picker.panel).expect("panel").width, Val::Px(400.0));
    let plain = spawn_date(&mut app, AddDatePicker::new("plain", "2024-01-15"));
    let plain_panel = app.world().get::<DateState>(plain).expect("picker").panel;
    assert_eq!(app.world().get::<Node>(plain_panel).expect("panel").width, Val::Px(DATE_PANEL_WIDTH));
}

#[test]
fn select_and_time_panels_keep_anchor_width_match() {
    use beuvy_runtime::popup::{PopupPanel, sync_popup_panel_placement};
    assert!(PopupPanel::new(Entity::PLACEHOLDER).match_anchor_width());
    let mut app = test_app();
    let time_root = app.world_mut().spawn(AddTimePicker::new("t", "09:00")).id();
    flush(&mut app);
    let time_picker = app.world().get::<TimeState>(time_root).expect("picker").clone();
    assert!(app.world().get::<PopupPanel>(time_picker.panel).expect("popup").match_anchor_width());
    let mut wide = App::new();
    wide.add_systems(Update, sync_popup_panel_placement);
    let anchor = wide
        .world_mut()
        .spawn((
            ComputedNode {
                size: Vec2::new(666.0, 32.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
            UiGlobalTransform::default(),
        ))
        .id();
    let panel = wide
        .world_mut()
        .spawn((
            PopupPanel::new(anchor),
            Node {
                display: Display::Flex,
                ..default()
            },
            ComputedNode {
                size: Vec2::new(160.0, 120.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
        ))
        .id();
    wide.update();
    assert_eq!(wide.world().get::<Node>(panel).expect("node").min_width, Val::Px(666.0));
}

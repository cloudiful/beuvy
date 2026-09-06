//! Date picker headless tests: build, fallback, grid, selection, ownership.
use super::date_picker::{DatePicker, DatePickerDayButton, DatePickerNavButton, date_for_cell};
use super::tests::{click_button, flush, foreign_click, spawn_date, test_app, trigger_label};
use super::{AddDatePicker, FALLBACK_DATE_ISO, PICKER_PANEL_Z};
use crate::{CalendarMonth, DateRange, DateValue};
use beuvy_runtime::MouseWheelScroll;
use beuvy_runtime::button::{ActiveButton, AddButton, Button, DisabledButton};
use beuvy_runtime::popup::PopupPanel;
use bevy::ecs::message::Messages;
use bevy::input::ButtonInput;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;

#[test]
fn date_builder_materializes_trigger_and_hidden_panel() {
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("dob", "2024-01-15"));
    let picker = app.world().get::<DatePicker>(root).expect("picker").clone();
    assert_eq!(picker.value.to_iso(), "2024-01-15");
    assert!(!picker.open);
    assert!(
        app.world().get::<Button>(picker.trigger).is_some()
            || app.world().get::<AddButton>(picker.trigger).is_some()
    );
    let panel = app.world().get::<PopupPanel>(picker.panel).expect("popup");
    assert_eq!(panel.anchor(), picker.trigger);
    let node = app.world().get::<Node>(picker.panel).expect("panel node");
    assert_eq!(node.display, Display::None);
    assert_eq!(node.position_type, PositionType::Absolute);
    assert_eq!(node.overflow, Overflow::scroll_y());
    assert!(app.world().get::<ScrollPosition>(picker.panel).is_some());
    assert!(app.world().get::<MouseWheelScroll>(picker.panel).is_some());
    assert_eq!(
        app.world().get::<GlobalZIndex>(picker.panel),
        Some(&GlobalZIndex(PICKER_PANEL_Z))
    );
    let days = app
        .world_mut()
        .query::<&DatePickerDayButton>()
        .iter(app.world())
        .count();
    assert_eq!(days, 42);
}

#[test]
fn date_invalid_fallback_prefers_min_then_default_and_clamps() {
    let mut app = test_app();
    let min = DateValue::from_iso("2024-01-10").unwrap();
    let max = DateValue::from_iso("2024-01-20").unwrap();
    let range = DateRange::new(Some(min), Some(max)).unwrap();
    let root = spawn_date(&mut app, AddDatePicker::new("a", "bogus").with_range(range));
    assert_eq!(
        app.world().get::<DatePicker>(root).expect("picker").value,
        min
    );
    let root2 = app.world_mut().spawn(AddDatePicker::new("b", "bogus")).id();
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<DatePicker>(root2)
            .expect("picker")
            .value
            .to_iso(),
        FALLBACK_DATE_ISO
    );
    let root3 = app
        .world_mut()
        .spawn(AddDatePicker::new("c", "2024-02-01").with_range(range))
        .id();
    flush(&mut app);
    assert_eq!(
        app.world().get::<DatePicker>(root3).expect("picker").value,
        max
    );
}

#[test]
fn date_month_nav_is_boundary_safe_and_monday_first_6x7() {
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("m", "2024-01-15"));
    flush(&mut app);
    let picker = app.world().get::<DatePicker>(root).expect("picker").clone();
    assert_eq!(picker.visible_month, CalendarMonth::new(2024, 1).unwrap());
    assert_eq!(picker.visible_month.cells().len(), 42);
    assert_eq!(picker.visible_month.cells()[0], Some(1));
    assert_eq!(picker.visible_month.first_weekday(), crate::Weekday::Monday);
    let range = DateRange::new(
        Some(DateValue::from_iso("2024-01-10").unwrap()),
        Some(DateValue::from_iso("2024-01-20").unwrap()),
    )
    .unwrap();
    let root2 = spawn_date(
        &mut app,
        AddDatePicker::new("r", "2024-01-15").with_range(range),
    );
    flush(&mut app);
    let picker2 = app
        .world()
        .get::<DatePicker>(root2)
        .expect("picker")
        .clone();
    let cells = picker2.visible_month.cells();
    let cell9 = cells
        .iter()
        .position(|cell| *cell == Some(9))
        .expect("cell9") as u8;
    let cell15 = cells
        .iter()
        .position(|cell| *cell == Some(15))
        .expect("cell15") as u8;
    let mut day_query = app.world_mut().query::<(Entity, &DatePickerDayButton)>();
    let entity9 = day_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root2 && marker.cell == cell9)
        .map(|(entity, _)| entity)
        .expect("day9");
    let entity15 = day_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root2 && marker.cell == cell15)
        .map(|(entity, _)| entity)
        .expect("day15");
    assert!(
        app.world().get::<DisabledButton>(entity9).is_some(),
        "range-outside disabled"
    );
    assert!(
        app.world().get::<DisabledButton>(entity15).is_none(),
        "in-range enabled"
    );
    let outside = day_query
        .iter(app.world())
        .find(|(_, marker)| {
            marker.picker == root2 && date_for_cell(picker2.visible_month, marker.cell).is_none()
        })
        .map(|(entity, _)| entity)
        .expect("outside");
    assert!(app.world().get::<DisabledButton>(outside).is_some());
    let edge = spawn_date(&mut app, AddDatePicker::new("e", "0001-01-15"));
    assert_eq!(
        app.world()
            .get::<DatePicker>(edge)
            .expect("picker")
            .visible_month
            .previous(),
        None
    );
    let mut nav_query = app.world_mut().query::<(Entity, &DatePickerNavButton)>();
    let prev = nav_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == edge && marker.delta == -1)
        .map(|(entity, _)| entity)
        .expect("prev");
    click_button(&mut app, prev);
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<DatePicker>(edge)
            .expect("picker")
            .visible_month,
        CalendarMonth::new(1, 1).unwrap()
    );
    let edge2 = spawn_date(&mut app, AddDatePicker::new("e2", "9999-12-15"));
    let mut nav_query2 = app.world_mut().query::<(Entity, &DatePickerNavButton)>();
    let next = nav_query2
        .iter(app.world())
        .find(|(_, marker)| marker.picker == edge2 && marker.delta == 1)
        .map(|(entity, _)| entity)
        .expect("next");
    click_button(&mut app, next);
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<DatePicker>(edge2)
            .expect("picker")
            .visible_month,
        CalendarMonth::new(9999, 12).unwrap()
    );
    let mid = spawn_date(&mut app, AddDatePicker::new("mid", "2024-01-15"));
    let mut nav_mid = app.world_mut().query::<(Entity, &DatePickerNavButton)>();
    let mid_next = nav_mid
        .iter(app.world())
        .find(|(_, marker)| marker.picker == mid && marker.delta == 1)
        .map(|(entity, _)| entity)
        .expect("mid next");
    click_button(&mut app, mid_next);
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<DatePicker>(mid)
            .expect("picker")
            .visible_month,
        CalendarMonth::new(2024, 2).unwrap()
    );
}

#[test]
fn date_day_selection_updates_value_label_and_typed_message() {
    use super::date_picker::DatePickerValueChangedMessage;
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("d", "2024-01-15"));
    app.world_mut()
        .resource_mut::<Messages<DatePickerValueChangedMessage>>()
        .clear();
    let picker = app.world().get::<DatePicker>(root).expect("picker").clone();
    let cell20 = picker
        .visible_month
        .cells()
        .iter()
        .position(|cell| *cell == Some(20))
        .expect("cell20") as u8;
    let target = app
        .world_mut()
        .query::<(Entity, &DatePickerDayButton)>()
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.cell == cell20)
        .map(|(entity, _)| entity)
        .expect("day20");
    click_button(&mut app, target);
    app.update();
    let updated = app.world().get::<DatePicker>(root).expect("picker").clone();
    assert_eq!(updated.value.to_iso(), "2024-01-20");
    let messages: Vec<_> = app
        .world()
        .resource::<Messages<DatePickerValueChangedMessage>>()
        .iter_current_update_messages()
        .cloned()
        .collect();
    assert!(
        messages
            .iter()
            .any(|message| message.entity == root && message.value.to_iso() == "2024-01-20")
    );
    flush(&mut app);
    assert_eq!(trigger_label(&app, updated.trigger), "2024-01-20");
    assert!(app.world().get::<ActiveButton>(target).is_some());
}

#[test]
fn open_close_ownership_escape_and_scroll_preserved() {
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("o", "2024-01-15"));
    let picker = app.world().get::<DatePicker>(root).expect("picker").clone();
    assert_eq!(
        app.world()
            .get::<Node>(picker.panel)
            .expect("panel")
            .display,
        Display::None
    );
    click_button(&mut app, picker.trigger);
    flush(&mut app);
    let opened = app.world().get::<DatePicker>(root).expect("picker").clone();
    assert!(opened.open);
    assert_eq!(
        app.world()
            .get::<Node>(opened.panel)
            .expect("panel")
            .display,
        Display::Flex
    );
    assert!(app.world().get::<ActiveButton>(opened.trigger).is_some());
    app.world_mut()
        .get_mut::<ScrollPosition>(opened.panel)
        .expect("scroll")
        .0 = Vec2::new(0.0, 24.0);
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<ScrollPosition>(opened.panel)
            .expect("scroll")
            .0,
        Vec2::new(0.0, 24.0)
    );
    foreign_click(&mut app, opened.trigger);
    app.update();
    assert!(app.world().get::<DatePicker>(root).expect("picker").open);
    let day = app
        .world_mut()
        .query::<(Entity, &DatePickerDayButton)>()
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root)
        .map(|(entity, _)| entity)
        .expect("day");
    foreign_click(&mut app, day);
    app.update();
    assert!(app.world().get::<DatePicker>(root).expect("picker").open);
    let foreign = app.world_mut().spawn_empty().id();
    foreign_click(&mut app, foreign);
    flush(&mut app);
    assert!(!app.world().get::<DatePicker>(root).expect("picker").open);
    assert_eq!(
        app.world()
            .get::<Node>(opened.panel)
            .expect("panel")
            .display,
        Display::None
    );
    click_button(&mut app, picker.trigger);
    flush(&mut app);
    assert!(app.world().get::<DatePicker>(root).expect("picker").open);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    flush(&mut app);
    assert!(!app.world().get::<DatePicker>(root).expect("picker").open);
    assert_eq!(
        app.world().resource::<InputFocus>().get(),
        Some(picker.trigger)
    );
}

#[test]
fn date_cells_use_compact_root_and_none_stays_transparent() {
    use super::date_picker::date_for_cell;
    use super::shared::DATE_CELL_CLASS;
    use beuvy_runtime::button::{Button, DisabledButton};
    let patch = beuvy_runtime::parse_utility_classes("button-root date-cell-root")
        .expect("date-cell-root resolves");
    assert_eq!(
        patch.min_height,
        Some(beuvy_runtime::utility::UtilityVal::Px(32.0))
    );
    assert_eq!(
        patch.height,
        Some(beuvy_runtime::utility::UtilityVal::Px(32.0))
    );
    assert_eq!(
        patch.border_radius,
        Some(beuvy_runtime::utility::UtilityVal::Px(6.0))
    );
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("compact", "2024-01-15"));
    flush(&mut app);
    let picker = app.world().get::<DatePicker>(root).expect("picker").clone();
    let mut days = app.world_mut().query::<(Entity, &DatePickerDayButton)>();
    let real = days
        .iter(app.world())
        .find(|(_, m)| m.picker == root && date_for_cell(picker.visible_month, m.cell).is_some())
        .map(|(e, _)| e)
        .expect("real");
    let node = app.world().get::<Node>(real).expect("cell node");
    assert_eq!(node.min_height, Val::Px(32.0));
    assert!((node.height == Val::Px(32.0)) || (node.min_height == Val::Px(32.0)));
    assert_eq!(
        app.world().get::<Button>(real).expect("button").name,
        format!(
            "compact_day_{}",
            app.world()
                .get::<DatePickerDayButton>(real)
                .expect("marker")
                .cell
        )
    );
    let empty = days
        .iter(app.world())
        .find(|(_, m)| m.picker == root && date_for_cell(picker.visible_month, m.cell).is_none())
        .map(|(e, _)| e)
        .expect("empty");
    assert!(app.world().get::<DisabledButton>(empty).is_some());
    assert_eq!(
        app.world().get::<bevy::picking::Pickable>(empty),
        Some(&bevy::picking::Pickable::IGNORE)
    );
    assert_eq!(
        app.world().get::<BackgroundColor>(empty).expect("bg").0,
        Color::NONE
    );
    assert_eq!(DATE_CELL_CLASS, "date-cell-root");
}

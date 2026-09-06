//! Empty date-cell regression tests: absent visuals with an intact 42-cell grid.
use super::date_picker::{DatePickerDayButton, date_for_cell};
use super::tests::{click_button, flush, spawn_date, test_app};
use super::{AddDatePicker, DatePicker as DateState};
use bevy::picking::Pickable;
use bevy::prelude::*;

#[test]
fn empty_date_cells_are_visually_absent_but_keep_42_grid() {
    use beuvy_runtime::button::{Button, DisabledButton};
    use beuvy_runtime::interaction_style::{UiDisabled, UiStateVisualStyles};

    let mut app = test_app();
    // January 2024 is Monday-first with offset 0: days 1..=31 fill cells
    // 0..=30, trailing cells 31..=41 are out-of-month `None`.
    let root = spawn_date(&mut app, AddDatePicker::new("v", "2024-01-15"));
    flush(&mut app);
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    assert_eq!(picker.visible_month.cells().len(), 42);

    let grid_children = app
        .world()
        .get::<Children>(picker.panel)
        .expect("panel children")
        .to_vec();
    assert_eq!(grid_children.len(), 2);
    let grid = grid_children[1];
    let cells = app
        .world()
        .get::<Children>(grid)
        .expect("grid kids")
        .to_vec();
    assert_eq!(cells.len(), 42, "6x7 Monday-first slots preserved");

    let mut day_query = app.world_mut().query::<(Entity, &DatePickerDayButton)>();
    let mut ordered: Vec<(u8, Entity)> = day_query
        .iter(app.world())
        .filter(|(_, marker)| marker.picker == root)
        .map(|(entity, marker)| (marker.cell, entity))
        .collect();
    ordered.sort_by_key(|(cell, _)| *cell);
    assert_eq!(ordered.len(), 42);
    for (index, (cell, _)) in ordered.iter().enumerate() {
        assert_eq!(*cell, index as u8, "weekday column alignment preserved");
        let (_, entity) = ordered[index];
        let name = app
            .world()
            .get::<Button>(entity)
            .map(|button| button.name.clone())
            .unwrap_or_default();
        assert_eq!(name, format!("v_day_{index}"), "stable cell name");
    }

    // Trailing out-of-month slots stay in the tree but render nothing.
    for (cell, entity) in &ordered {
        let is_empty = date_for_cell(picker.visible_month, *cell).is_none();
        if !is_empty {
            continue;
        }
        assert!(
            app.world().get::<DisabledButton>(*entity).is_some(),
            "empty cell {cell} stays disabled"
        );
        assert!(
            app.world().get::<UiDisabled>(*entity).is_some(),
            "empty cell {cell} carries visual disabled state"
        );
        assert_eq!(
            app.world().get::<Pickable>(*entity),
            Some(&Pickable::IGNORE),
            "empty cell {cell} ignores picking"
        );
        let background = app
            .world()
            .get::<BackgroundColor>(*entity)
            .expect("empty background");
        assert_eq!(
            background.0,
            Color::NONE,
            "empty cell {cell} has no background"
        );
        let border = app
            .world()
            .get::<BorderColor>(*entity)
            .expect("empty border");
        assert_eq!(border.top, Color::NONE, "empty cell {cell} has no border");
        assert_eq!(border.right, Color::NONE);
        assert_eq!(border.bottom, Color::NONE);
        assert_eq!(border.left, Color::NONE);
        let styles = app
            .world()
            .get::<UiStateVisualStyles>(*entity)
            .expect("empty styles");
        for patch in [
            &styles.base,
            &styles.hover,
            &styles.active,
            &styles.focus,
            &styles.disabled,
        ] {
            assert_eq!(
                patch.background_color.as_deref(),
                Some("#00000000"),
                "empty cell {cell} cannot reapply disabled background"
            );
            assert_eq!(
                patch.border_color.as_deref(),
                Some("#00000000"),
                "empty cell {cell} cannot reapply disabled border"
            );
        }
        assert!(
            app.world()
                .get::<beuvy_runtime::button::ActiveButton>(*entity)
                .is_none(),
            "empty cell {cell} never active"
        );
    }

    // A real day keeps the normal button frame and picking.
    // NOTE: headless `test_app` has no `UiStateStylePlugin`, so `BackgroundColor`
    // stays `NONE` (button-build initial) for real days; the style override is
    // the source-of-truth the resolver turns into a themed frame in real apps.
    let (real_cell, real_entity) = ordered
        .iter()
        .find(|(cell, _)| date_for_cell(picker.visible_month, *cell).is_some())
        .copied()
        .expect("real day");
    assert_ne!(
        app.world().get::<Pickable>(real_entity),
        Some(&Pickable::IGNORE),
        "real cell {real_cell} stays pickable"
    );
    let styles = app
        .world()
        .get::<UiStateVisualStyles>(real_entity)
        .expect("real styles");
    assert_ne!(
        styles.base.background_color.as_deref(),
        Some("#00000000"),
        "real cell {real_cell} keeps normal palette"
    );
    assert_ne!(
        styles.disabled.background_color.as_deref(),
        Some("#00000000"),
        "real cell {real_cell} keeps normal disabled palette"
    );
}

#[test]
fn empty_visuals_survive_month_navigation_and_restore() {
    use super::date_picker::DatePickerNavButton;
    use beuvy_runtime::button::DisabledButton;
    use beuvy_runtime::interaction_style::UiStateVisualStyles;

    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("n", "2024-01-15"));
    flush(&mut app);
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    assert_eq!(
        (picker.visible_month.year(), picker.visible_month.month()),
        (2024, 1)
    );

    // February 2024 (leap): offset 3, 29 days; leading 0..=2 and trailing
    // 32..=41 are empty. Navigation must keep empty slots transparent while
    // restoring real days to the normal frame.
    let mut nav_query = app.world_mut().query::<(Entity, &DatePickerNavButton)>();
    let next = nav_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.delta == 1)
        .map(|(entity, _)| entity)
        .expect("next");
    click_button(&mut app, next);
    flush(&mut app);
    flush(&mut app);
    let moved = app.world().get::<DateState>(root).expect("picker").clone();
    assert_eq!(
        (moved.visible_month.year(), moved.visible_month.month()),
        (2024, 2)
    );
    assert_eq!(moved.visible_month.cells().len(), 42);

    let mut day_query = app.world_mut().query::<(Entity, &DatePickerDayButton)>();
    let empties: Vec<(u8, Entity)> = day_query
        .iter(app.world())
        .filter(|(_, marker)| {
            marker.picker == root && date_for_cell(moved.visible_month, marker.cell).is_none()
        })
        .map(|(entity, marker)| (marker.cell, entity))
        .collect();
    assert!(!empties.is_empty(), "February has out-of-month slots");
    for (cell, entity) in &empties {
        assert!(
            app.world().get::<DisabledButton>(*entity).is_some(),
            "navigated empty {cell} stays disabled"
        );
        assert_eq!(
            app.world().get::<Pickable>(*entity),
            Some(&Pickable::IGNORE),
            "navigated empty {cell} stays non-interactive"
        );
        assert_eq!(
            app.world()
                .get::<BackgroundColor>(*entity)
                .expect("empty bg")
                .0,
            Color::NONE,
            "navigated empty {cell} stays background-free"
        );
        let styles = app
            .world()
            .get::<UiStateVisualStyles>(*entity)
            .expect("empty styles");
        assert_eq!(
            styles.disabled.background_color.as_deref(),
            Some("#00000000"),
            "sync cannot reapply disabled palette to empty {cell}"
        );
    }

    let grid = app
        .world()
        .get::<Children>(moved.panel)
        .expect("panel kids")
        .to_vec()[1];
    assert_eq!(
        app.world().get::<Children>(grid).expect("grid kids").len(),
        42,
        "navigation preserves 42-cell tree"
    );

    // A restored real day (e.g. Feb 1 at cell 3) is pickable with a normal
    // palette. Headless has no resolver, so `BackgroundColor` stays `NONE`;
    // styles prove the frame was restored for real apps.
    let restored = day_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.cell == 3)
        .map(|(entity, _)| entity)
        .expect("Feb 1 cell");
    assert!(date_for_cell(moved.visible_month, 3).is_some());
    assert_ne!(
        app.world().get::<Pickable>(restored),
        Some(&Pickable::IGNORE),
        "restored day is pickable"
    );
    let restored_styles = app
        .world()
        .get::<UiStateVisualStyles>(restored)
        .expect("restored styles");
    assert_ne!(
        restored_styles.base.background_color.as_deref(),
        Some("#00000000"),
        "restored day regains normal palette"
    );
}

#[test]
fn empty_cells_ignore_clicks_and_range_disabled_keeps_frame() {
    use beuvy_runtime::button::DisabledButton;

    let mut app = test_app();
    let range = crate::DateRange::new(
        Some(crate::DateValue::from_iso("2024-01-10").unwrap()),
        Some(crate::DateValue::from_iso("2024-01-20").unwrap()),
    )
    .unwrap();
    let root = spawn_date(
        &mut app,
        AddDatePicker::new("c", "2024-01-15").with_range(range),
    );
    flush(&mut app);
    let picker = app.world().get::<DateState>(root).expect("picker").clone();

    // Clicking an empty trailing cell must not change the value.
    let mut day_query = app.world_mut().query::<(Entity, &DatePickerDayButton)>();
    let empty = day_query
        .iter(app.world())
        .find(|(_, marker)| {
            marker.picker == root && date_for_cell(picker.visible_month, marker.cell).is_none()
        })
        .map(|(entity, _)| entity)
        .expect("empty");
    click_button(&mut app, empty);
    flush(&mut app);
    assert_eq!(
        app.world()
            .get::<DateState>(root)
            .expect("picker")
            .value
            .to_iso(),
        "2024-01-15",
        "empty click is ignored"
    );

    // Range-outside real days stay disabled but keep the normal frame
    // (unlike transparent empty slots). Headless has no resolver, so check
    // the style source-of-truth plus picking, not `BackgroundColor`.
    let cell9 = picker
        .visible_month
        .cells()
        .iter()
        .position(|cell| *cell == Some(9))
        .expect("cell9") as u8;
    let day9 = day_query
        .iter(app.world())
        .find(|(_, marker)| marker.picker == root && marker.cell == cell9)
        .map(|(entity, _)| entity)
        .expect("day9");
    assert!(app.world().get::<DisabledButton>(day9).is_some());
    assert_ne!(
        app.world().get::<Pickable>(day9),
        Some(&Pickable::IGNORE),
        "range-disabled day keeps disabled (not empty) interaction"
    );
    let day9_styles = app
        .world()
        .get::<beuvy_runtime::interaction_style::UiStateVisualStyles>(day9)
        .expect("day9 styles");
    assert_ne!(
        day9_styles.disabled.background_color.as_deref(),
        Some("#00000000"),
        "range-disabled day keeps normal disabled palette"
    );
}

#[test]
fn jan_to_feb_cell_node_layout_flips_without_stale_dimensions() {
    use super::date_picker::DatePickerNavButton;
    use beuvy_runtime::button::{Button, DisabledButton};
    fn assert_compact(app: &App, entity: Entity, cell: u8) {
        let node = app.world().get::<Node>(entity).expect("cell node");
        assert_eq!(node.min_height, Val::Px(32.0), "real {cell} compact height");
        assert_eq!(node.height, Val::Px(32.0), "real {cell} compact height");
        assert_eq!(node.min_width, Val::Px(32.0), "real {cell} compact width");
        assert_eq!(
            node.padding,
            UiRect::all(Val::Px(4.0)),
            "real {cell} compact padding"
        );
        assert_eq!(
            node.border_radius,
            BorderRadius::all(Val::Px(6.0)),
            "real {cell} compact radius"
        );
    }
    fn assert_default(app: &App, entity: Entity, cell: u8) {
        let node = app.world().get::<Node>(entity).expect("cell node");
        assert_eq!(
            node.min_height,
            Val::Px(42.0),
            "empty {cell} restores default height"
        );
        assert_ne!(
            node.padding,
            UiRect::all(Val::Px(4.0)),
            "empty {cell} restores default padding"
        );
        assert_ne!(
            node.border_radius,
            BorderRadius::all(Val::Px(6.0)),
            "empty {cell} restores default radius"
        );
    }
    let mut app = test_app();
    let root = spawn_date(&mut app, AddDatePicker::new("flip", "2024-01-15"));
    flush(&mut app);
    let picker = app.world().get::<DateState>(root).expect("picker").clone();
    assert_eq!((picker.visible_month.year(), picker.visible_month.month()), (2024, 1));
    let mut days = app.world_mut().query::<(Entity, &DatePickerDayButton)>();
    let cell0 = days.iter(app.world()).find(|(_, m)| m.picker == root && m.cell == 0).map(|(e, _)| e).expect("cell0");
    let cell31 = days.iter(app.world()).find(|(_, m)| m.picker == root && m.cell == 31).map(|(e, _)| e).expect("cell31");
    assert!(date_for_cell(picker.visible_month, 0).is_some());
    assert!(date_for_cell(picker.visible_month, 31).is_none());
    assert_compact(&app, cell0, 0);
    assert_default(&app, cell31, 31);
    let mut navs = app.world_mut().query::<(Entity, &DatePickerNavButton)>();
    let next = navs.iter(app.world()).find(|(_, m)| m.picker == root && m.delta == 1).map(|(e, _)| e).expect("next");
    click_button(&mut app, next);
    flush(&mut app);
    flush(&mut app);
    let moved = app.world().get::<DateState>(root).expect("picker").clone();
    assert_eq!((moved.visible_month.year(), moved.visible_month.month()), (2024, 2));
    assert!(date_for_cell(moved.visible_month, 0).is_none());
    assert!(date_for_cell(moved.visible_month, 31).is_some());
    assert_default(&app, cell0, 0);
    assert_compact(&app, cell31, 31);
    assert_eq!(app.world_mut().query::<&DatePickerDayButton>().iter(app.world()).filter(|m| m.picker == root).count(), 42);
    assert_eq!(app.world().get::<Button>(cell0).expect("button").name, "flip_day_0");
    assert_eq!(app.world().get::<Button>(cell31).expect("button").name, "flip_day_31");
    assert_eq!(app.world().get::<Pickable>(cell0), Some(&Pickable::IGNORE));
    assert!(app.world().get::<DisabledButton>(cell0).is_some());
    assert_ne!(app.world().get::<Pickable>(cell31), Some(&Pickable::IGNORE));
}

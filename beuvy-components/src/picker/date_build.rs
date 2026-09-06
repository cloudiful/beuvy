//! Date picker build: trigger plus hidden popup with header + 7-column grid.
use super::date_picker::{
    DatePicker, DatePickerDayButton, DatePickerGrid, DatePickerHeader, DatePickerMonthLabel,
    DatePickerNavButton, DatePickerPanel, DatePickerTrigger, DatePickerWeekdayLabel,
    DatePickerWeekdayRow, WEEKDAY_LABELS,
};
use super::shared::{
    DATE_CELL_CLASS, DATE_PANEL_MAX_HEIGHT, PICKER_PANEL_Z, date_picker_panel_node, month_title,
    picker_root_node,
};
use crate::{CalendarMonth, DateValue};
use beuvy_runtime::AddText;
use beuvy_runtime::build_pending::UiBuildPending;
use beuvy_runtime::button::AddButton;
use beuvy_runtime::popup::PopupPanel;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::text::{Justify, TextLayout};
use bevy::ui::RepeatedGridTrack;

/// Builds triggers plus hidden popups from [`super::date_picker::AddDatePicker`].
pub fn add_date_picker(
    mut commands: Commands,
    query: Query<(Entity, &super::date_picker::AddDatePicker)>,
) {
    for (entity, builder) in &query {
        let builder = builder.clone();
        let value = builder.resolved_value();
        let visible = CalendarMonth::new(value.year(), value.month()).expect("valid month");
        let root_node = picker_root_node(builder.class.as_deref());
        let panel_node = date_picker_panel_node(builder.panel_class.as_deref());
        commands
            .entity(entity)
            .queue_silenced(move |mut root: EntityWorldMut| {
                let picker = root.id();
                let trigger = root.world_scope(|world| {
                    world
                        .spawn((
                            DatePickerTrigger { picker },
                            AddButton {
                                name: format!("{}_trigger", builder.name),
                                text: value.to_iso(),
                                class: builder.class.clone(),
                                ..default()
                            },
                        ))
                        .id()
                });
                let panel = root.world_scope(|world| {
                    world
                        .spawn((
                            DatePickerPanel { picker },
                            PopupPanel::new(trigger)
                                .with_max_height(DATE_PANEL_MAX_HEIGHT)
                                .with_match_anchor_width(false),
                            panel_node.clone(),
                            ScrollPosition::default(),
                            beuvy_runtime::MouseWheelScroll,
                            GlobalZIndex(PICKER_PANEL_Z),
                            Visibility::Visible,
                        ))
                        .id()
                });
                let header = root.world_scope(|world| {
                    world
                        .spawn((
                            DatePickerHeader { picker },
                            Pickable::IGNORE,
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                width: Val::Percent(100.0),
                                ..default()
                            },
                        ))
                        .id()
                });
                let nav_row = root.world_scope(|world| {
                    world
                        .spawn((
                            Pickable::IGNORE,
                            Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: Val::Px(8.0),
                                width: Val::Percent(100.0),
                                ..default()
                            },
                        ))
                        .id()
                });
                let weekday_row = root.world_scope(|world| {
                    world
                        .spawn((
                            DatePickerWeekdayRow { picker },
                            Pickable::IGNORE,
                            Node {
                                display: Display::Grid,
                                grid_template_columns: vec![RepeatedGridTrack::flex(7, 1.0)],
                                column_gap: Val::Px(4.0),
                                row_gap: Val::Px(4.0),
                                width: Val::Percent(100.0),
                                ..default()
                            },
                        ))
                        .id()
                });
                let grid = root.world_scope(|world| {
                    world
                        .spawn((
                            DatePickerGrid { picker },
                            Pickable::IGNORE,
                            Node {
                                display: Display::Grid,
                                grid_template_columns: vec![RepeatedGridTrack::flex(7, 1.0)],
                                column_gap: Val::Px(4.0),
                                row_gap: Val::Px(4.0),
                                width: Val::Percent(100.0),
                                ..default()
                            },
                        ))
                        .id()
                });
                let (prev, title, next) = root.world_scope(|world| {
                    let prev_disabled = visible.previous().is_none();
                    let next_disabled = visible.next().is_none();
                    let prev = world
                        .spawn((
                            DatePickerNavButton { picker, delta: -1 },
                            AddButton {
                                name: format!("{}_prev", builder.name),
                                text: "<".into(),
                                disabled: prev_disabled,
                                ..default()
                            },
                        ))
                        .id();
                    let title = world
                        .spawn((
                            DatePickerMonthLabel { picker },
                            Pickable::IGNORE,
                            Node {
                                flex_grow: 1.0,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            AddText {
                                text: month_title(visible.year(), visible.month()),
                                layout: TextLayout::justify(Justify::Center),
                                ..default()
                            },
                        ))
                        .id();
                    let next = world
                        .spawn((
                            DatePickerNavButton { picker, delta: 1 },
                            AddButton {
                                name: format!("{}_next", builder.name),
                                text: ">".into(),
                                disabled: next_disabled,
                                ..default()
                            },
                        ))
                        .id();
                    (prev, title, next)
                });
                let weekdays = root.world_scope(|world| {
                    WEEKDAY_LABELS
                        .iter()
                        .enumerate()
                        .map(|(index, label)| {
                            world
                                .spawn((
                                    DatePickerWeekdayLabel {
                                        picker,
                                        weekday: index as u8,
                                    },
                                    Pickable::IGNORE,
                                    Node {
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        width: Val::Percent(100.0),
                                        ..default()
                                    },
                                    AddText {
                                        text: label.to_string(),
                                        color: beuvy_runtime::style::text_secondary_color(),
                                        layout: TextLayout::justify(Justify::Center),
                                        ..default()
                                    },
                                ))
                                .id()
                        })
                        .collect::<Vec<_>>()
                });
                root.world_scope(|world| {
                    world.entity_mut(nav_row).add_children(&[prev, title, next]);
                    world.entity_mut(weekday_row).add_children(&weekdays);
                    world
                        .entity_mut(header)
                        .add_children(&[nav_row, weekday_row]);
                    world.entity_mut(panel).add_children(&[header, grid]);
                    for cell in 0..42u8 {
                        let (text, disabled, is_empty) = match visible.cells()[usize::from(cell)] {
                            None => (String::new(), true, true),
                            Some(day) => match DateValue::new(visible.year(), visible.month(), day)
                            {
                                Ok(date) => (day.to_string(), !builder.range.contains(date), false),
                                Err(_) => (String::new(), true, true),
                            },
                        };
                        let day = if is_empty {
                            world
                                .spawn((
                                    DatePickerDayButton { picker, cell },
                                    Pickable::IGNORE,
                                    AddButton {
                                        name: format!("{}_day_{cell}", builder.name),
                                        text,
                                        disabled,
                                        ..default()
                                    },
                                ))
                                .id()
                        } else {
                            world
                                .spawn((
                                    DatePickerDayButton { picker, cell },
                                    AddButton {
                                        name: format!("{}_day_{cell}", builder.name),
                                        text,
                                        disabled,
                                        class: Some(DATE_CELL_CLASS.to_string()),
                                        ..default()
                                    },
                                ))
                                .id()
                        };
                        world.entity_mut(grid).add_child(day);
                    }
                });
                root.world_scope(|world| {
                    world.entity_mut(picker).add_children(&[trigger, panel]);
                });
                root.insert((
                    root_node,
                    DatePicker {
                        name: builder.name.clone(),
                        value,
                        range: builder.range,
                        visible_month: visible,
                        trigger,
                        panel,
                        open: false,
                    },
                    Visibility::Visible,
                ));
                root.remove::<super::date_picker::AddDatePicker>();
                if root.contains::<UiBuildPending>() {
                    root.remove::<UiBuildPending>();
                }
            });
    }
}

#[cfg(test)]
mod month_header_tests {
    use super::super::AddDatePicker;
    use super::super::date_picker::{
        DatePicker, DatePickerDayButton, DatePickerMonthLabel, DatePickerNavButton,
        DatePickerWeekdayLabel, DatePickerWeekdayRow, WEEKDAY_LABELS,
    };
    use super::super::shared::month_title;
    use super::super::tests::{click_button, flush, spawn_date, test_app};
    use beuvy_runtime::AddText;
    use bevy::picking::Pickable;
    use bevy::prelude::*;

    #[test]
    fn month_title_uses_english_month_and_year() {
        assert_eq!(month_title(2024, 5), "May 2024");
        assert_eq!(month_title(2024, 1), "January 2024");
        assert_eq!(month_title(1999, 12), "December 1999");
    }

    #[test]
    fn weekday_header_is_monday_first_and_non_pickable() {
        let mut app = test_app();
        let root = spawn_date(&mut app, AddDatePicker::new("h", "2024-05-15"));
        let title = app
            .world_mut()
            .query::<(Entity, &DatePickerMonthLabel)>()
            .iter(app.world())
            .find(|(_, marker)| marker.picker == root)
            .map(|(entity, _)| entity)
            .expect("month title");
        assert_eq!(
            app.world().get::<AddText>(title).expect("title text").text,
            "May 2024"
        );
        assert_eq!(app.world().get::<Pickable>(title), Some(&Pickable::IGNORE));
        let row = app
            .world_mut()
            .query::<(Entity, &DatePickerWeekdayRow)>()
            .iter(app.world())
            .find(|(_, marker)| marker.picker == root)
            .map(|(entity, _)| entity)
            .expect("weekday row");
        assert_eq!(app.world().get::<Pickable>(row), Some(&Pickable::IGNORE));
        let row_node = app.world().get::<Node>(row).expect("weekday node");
        assert_eq!(row_node.display, Display::Grid);
        let kids = app
            .world()
            .get::<Children>(row)
            .expect("weekday kids")
            .to_vec();
        assert_eq!(kids.len(), 7, "Mon..Sun header labels");
        for (index, kid) in kids.iter().enumerate() {
            let marker = app
                .world()
                .get::<DatePickerWeekdayLabel>(*kid)
                .expect("weekday label");
            assert_eq!(marker.picker, root);
            assert_eq!(marker.weekday, index as u8);
            assert_eq!(
                app.world().get::<AddText>(*kid).expect("label text").text,
                WEEKDAY_LABELS[index]
            );
            assert_eq!(
                app.world().get::<AddText>(*kid).expect("label text").color,
                beuvy_runtime::style::text_secondary_color(),
                "weekday stays visually subordinate"
            );
            assert_eq!(
                app.world().get::<Pickable>(*kid),
                Some(&Pickable::IGNORE),
                "weekday label ignores picking"
            );
            assert!(
                app.world()
                    .get::<beuvy_runtime::button::Button>(*kid)
                    .is_none(),
                "weekday label never uses giant button styles"
            );
            assert!(
                app.world().get::<DatePickerDayButton>(*kid).is_none(),
                "weekday label is not a day cell"
            );
        }
        assert_eq!(
            WEEKDAY_LABELS,
            ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        );
        let days = app
            .world_mut()
            .query::<&DatePickerDayButton>()
            .iter(app.world())
            .filter(|marker| marker.picker == root)
            .count();
        assert_eq!(days, 42, "weekday row adds no day entities");
        let next = app
            .world_mut()
            .query::<(Entity, &DatePickerNavButton)>()
            .iter(app.world())
            .find(|(_, marker)| marker.picker == root && marker.delta == 1)
            .map(|(entity, _)| entity)
            .expect("next");
        click_button(&mut app, next);
        flush(&mut app);
        let picker = app.world().get::<DatePicker>(root).expect("picker").clone();
        assert_eq!(
            (picker.visible_month.year(), picker.visible_month.month()),
            (2024, 6)
        );
        assert_eq!(
            app.world().get::<AddText>(title).expect("moved title").text,
            "June 2024",
            "navigation updates the visible month title"
        );
    }
}

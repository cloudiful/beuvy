//! Date picker build: trigger plus hidden popup with header + 7-column grid.
use super::date_picker::{
    DatePicker, DatePickerDayButton, DatePickerGrid, DatePickerHeader, DatePickerMonthLabel,
    DatePickerNavButton, DatePickerPanel, DatePickerTrigger,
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
                root.world_scope(|world| {
                    world.entity_mut(header).add_children(&[prev, title, next]);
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

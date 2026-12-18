//! Time picker build: trigger plus hidden popup.
use super::shared::{PICKER_PANEL_Z, TIME_PANEL_MAX_HEIGHT, picker_panel_node, picker_root_node};
use super::time_picker::{
    TimePicker, TimePickerPanel, TimePickerStepButton, TimePickerTrigger, TimePickerValueLabel,
    can_step,
};
use beuvy_runtime::AddText;
use beuvy_runtime::build_pending::UiBuildPending;
use beuvy_runtime::button::AddButton;
use beuvy_runtime::popup::PopupPanel;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::text::{Justify, TextLayout};

/// Builds triggers plus hidden popups from [`super::time_picker::AddTimePicker`].
pub fn add_time_picker(
    mut commands: Commands,
    query: Query<(Entity, &super::time_picker::AddTimePicker)>,
) {
    for (entity, builder) in &query {
        let builder = builder.clone();
        let value = builder.resolved_value();
        let root_node = picker_root_node(builder.class.as_deref());
        let mut panel_node =
            picker_panel_node(builder.panel_class.as_deref(), TIME_PANEL_MAX_HEIGHT);
        panel_node.flex_direction = FlexDirection::Row;
        panel_node.align_items = AlignItems::Center;
        panel_node.justify_content = JustifyContent::SpaceBetween;
        panel_node.column_gap = Val::Px(8.0);
        commands
            .entity(entity)
            .queue_silenced(move |mut root: EntityWorldMut| {
                let picker = root.id();
                let trigger = root.world_scope(|world| {
                    world
                        .spawn((
                            TimePickerTrigger { picker },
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
                            TimePickerPanel { picker },
                            beuvy_runtime::overlay::DismissiblePopup,
                            PopupPanel::new(trigger).with_max_height(TIME_PANEL_MAX_HEIGHT),
                            panel_node.clone(),
                            ScrollPosition::default(),
                            beuvy_runtime::MouseWheelScroll,
                            GlobalZIndex(PICKER_PANEL_Z),
                            Visibility::Visible,
                        ))
                        .id()
                });
                let (prev, label, next) = root.world_scope(|world| {
                    let prev_disabled = !can_step(value, builder.range, builder.step, -1);
                    let next_disabled = !can_step(value, builder.range, builder.step, 1);
                    let prev = world
                        .spawn((
                            TimePickerStepButton { picker, delta: -1 },
                            AddButton {
                                name: format!("{}_prev", builder.name),
                                text: "<".into(),
                                disabled: prev_disabled,
                                ..default()
                            },
                        ))
                        .id();
                    let label = world
                        .spawn((
                            TimePickerValueLabel { picker },
                            Pickable::IGNORE,
                            Node {
                                flex_grow: 1.0,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            AddText {
                                text: value.to_iso(),
                                layout: TextLayout::justify(Justify::Center),
                                ..default()
                            },
                        ))
                        .id();
                    let next = world
                        .spawn((
                            TimePickerStepButton { picker, delta: 1 },
                            AddButton {
                                name: format!("{}_next", builder.name),
                                text: ">".into(),
                                disabled: next_disabled,
                                ..default()
                            },
                        ))
                        .id();
                    (prev, label, next)
                });
                root.world_scope(|world| {
                    world.entity_mut(panel).add_children(&[prev, label, next]);
                });
                root.world_scope(|world| {
                    world.entity_mut(picker).add_children(&[trigger, panel]);
                });
                root.insert((
                    root_node,
                    TimePicker {
                        name: builder.name.clone(),
                        value,
                        range: builder.range,
                        step: builder.step,
                        trigger,
                        panel,
                        open: false,
                    },
                    Visibility::Visible,
                ));
                root.remove::<super::time_picker::AddTimePicker>();
                if root.contains::<UiBuildPending>() {
                    root.remove::<UiBuildPending>();
                }
            });
    }
}

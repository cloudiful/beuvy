use crate::runtime::state::{DeclarativeLabelForTarget, DeclarativeLabelNode};
use beuvy_components::{DatePicker, TimePicker};
use beuvy_runtime::button::DisabledButton;
use beuvy_runtime::input::{InputField, InputValueChangedMessage};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

pub(crate) fn handle_declarative_label_click(
    mut events: MessageReader<PointerClick>,
    mut input_focus: ResMut<InputFocus>,
    labels: Query<&DeclarativeLabelForTarget>,
    mut fields: ParamSet<(
        Query<(Entity, &Name, &InputField), With<InputField>>,
        Query<&mut InputField>,
    )>,
    date_pickers: Query<(Entity, &DatePicker, Has<DisabledButton>)>,
    time_pickers: Query<(Entity, &TimePicker, Has<DisabledButton>)>,
    mut value_changed: MessageWriter<InputValueChangedMessage>,
) {
    for event in events.read() {
        if event.button != PointerButton::Primary {
            continue;
        }
        let Ok(label) = labels.get(event.entity) else {
            continue;
        };
        if let Some((picker_entity, picker_disabled)) = date_pickers
            .iter()
            .find(|(_, picker, _)| picker.name == label.0.as_str())
            .map(|(entity, _, disabled)| (entity, disabled))
            .or_else(|| {
                time_pickers
                    .iter()
                    .find(|(_, picker, _)| picker.name == label.0.as_str())
                    .map(|(entity, _, disabled)| (entity, disabled))
            })
        {
            // Disabled pickers ignore label activation entirely: no focus (and
            // therefore no downstream open), mirroring disabled-button clicks
            // emitting no `ButtonClickMessage`.
            if picker_disabled {
                continue;
            }
            // Picker roots own open/display/focus via their trigger; focusing the
            // root keeps label activation consistent without toggling a value.
            // Prefer an input target when both share a name (inputs toggle).
            let input_target = fields
                .p0()
                .iter()
                .find(|(_, name, _)| name.as_str() == label.0.as_str())
                .map(|(entity, _, _)| entity);
            if input_target.is_none() {
                input_focus.set(picker_entity, FocusCause::Pressed);
                continue;
            }
        }
        let Some((target_entity, target_input_type, target_checked, target_name)) = fields
            .p0()
            .iter()
            .find(|(_, name, _)| name.as_str() == label.0.as_str())
            .map(|(entity, _, field)| {
                (entity, field.input_type, field.checked, field.name.clone())
            })
        else {
            continue;
        };
        if let Ok(mut field) = fields.p1().get_mut(target_entity) {
            if field.input_type == beuvy_runtime::input::InputType::Checkbox {
                field.checked = !field.checked;
                value_changed.write(InputValueChangedMessage {
                    entity: target_entity,
                    name: field.name.clone(),
                    value: field.submitted_value(),
                    runtime_value: beuvy_runtime::input::InputRuntimeValue::Bool(field.checked),
                });
            } else if target_input_type == beuvy_runtime::input::InputType::Radio && !target_checked
            {
                let radio_group = target_name;
                let radio_targets = fields
                    .p0()
                    .iter()
                    .filter_map(|(entity, _, field)| {
                        (field.input_type == beuvy_runtime::input::InputType::Radio
                            && field.name == radio_group)
                            .then_some(entity)
                    })
                    .collect::<Vec<_>>();
                for radio_target in radio_targets {
                    if let Ok(mut radio_field) = fields.p1().get_mut(radio_target) {
                        let next_checked = radio_target == target_entity;
                        if radio_field.checked != next_checked {
                            radio_field.checked = next_checked;
                            value_changed.write(InputValueChangedMessage {
                                entity: radio_target,
                                name: radio_field.name.clone(),
                                value: radio_field.submitted_value(),
                                runtime_value: beuvy_runtime::input::InputRuntimeValue::Text(
                                    radio_field.value().to_string(),
                                ),
                            });
                        }
                    }
                }
            }
        }
        input_focus.set(target_entity, FocusCause::Pressed);
    }
}

pub(crate) fn infer_wrapped_label_targets(
    mut commands: Commands,
    labels: Query<
        (Entity, &Children),
        (
            With<DeclarativeLabelNode>,
            Without<DeclarativeLabelForTarget>,
        ),
    >,
    inputs: Query<&Name, With<InputField>>,
    date_pickers: Query<&DatePicker>,
    time_pickers: Query<&TimePicker>,
) {
    for (entity, children) in &labels {
        let Some(target) = children.iter().find_map(|child| {
            inputs
                .get(child)
                .ok()
                .map(|name| name.as_str().to_string())
                .or_else(|| {
                    date_pickers
                        .get(child)
                        .ok()
                        .map(|picker| picker.name.clone())
                })
                .or_else(|| {
                    time_pickers
                        .get(child)
                        .ok()
                        .map(|picker| picker.name.clone())
                })
        }) else {
            continue;
        };
        if let Ok(mut entity_commands) = commands.get_entity(entity) {
            entity_commands.try_insert(DeclarativeLabelForTarget(target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use beuvy_components::{CalendarMonth, DateRange, DateValue};
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::Pointer;
    use bevy::picking::pointer::{Location, PointerId};

    fn test_date_picker(name: &str, iso: &str) -> DatePicker {
        let value = DateValue::from_iso(iso).expect("valid test date");
        DatePicker {
            name: name.to_string(),
            value,
            range: DateRange::unbounded(),
            visible_month: CalendarMonth::new(value.year(), value.month())
                .expect("valid test month"),
            trigger: Entity::PLACEHOLDER,
            panel: Entity::PLACEHOLDER,
            open: false,
        }
    }

    #[test]
    fn wrapped_picker_child_infers_label_target() {
        let mut app = App::new();
        app.add_systems(Update, infer_wrapped_label_targets);

        let picker = app
            .world_mut()
            .spawn(test_date_picker("dob", "2024-01-15"))
            .id();
        let label = app.world_mut().spawn(DeclarativeLabelNode).id();
        app.world_mut().entity_mut(label).add_child(picker);

        app.update();

        assert_eq!(
            app.world()
                .get::<DeclarativeLabelForTarget>(label)
                .map(|target| target.0.clone()),
            Some("dob".to_string())
        );
    }

    fn click_label(app: &mut App, label: Entity) {
        app.world_mut().write_message(PointerClick {
            entity: label,
            pointer: Pointer::new(
                PointerId::Mouse,
                Location {
                    target: NormalizedRenderTarget::None {
                        width: 1280,
                        height: 720,
                    },
                    position: Vec2::new(10.0, 10.0),
                },
            ),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            duration: std::time::Duration::ZERO,
            count: 1,
        });
    }

    fn label_click_app(app: &mut App) {
        app.init_resource::<InputFocus>()
            .add_message::<PointerClick>()
            .add_message::<InputValueChangedMessage>()
            .add_systems(Update, handle_declarative_label_click);
    }

    #[test]
    fn label_click_focuses_enabled_picker() {
        let mut app = App::new();
        label_click_app(&mut app);

        let picker = app
            .world_mut()
            .spawn(test_date_picker("dob", "2024-01-15"))
            .id();
        let label = app
            .world_mut()
            .spawn(DeclarativeLabelForTarget("dob".to_string()))
            .id();
        click_label(&mut app, label);
        app.update();

        assert_eq!(app.world().resource::<InputFocus>().get(), Some(picker));
    }

    #[test]
    fn label_click_suppresses_focus_for_disabled_picker() {
        let mut app = App::new();
        label_click_app(&mut app);

        let picker = app
            .world_mut()
            .spawn((
                test_date_picker("dob", "2024-01-15"),
                beuvy_runtime::button::DisabledButton,
            ))
            .id();
        let label = app
            .world_mut()
            .spawn(DeclarativeLabelForTarget("dob".to_string()))
            .id();
        click_label(&mut app, label);
        app.update();

        assert_eq!(
            app.world().resource::<InputFocus>().get(),
            None,
            "label activation must not focus a disabled picker"
        );
        let _ = picker;
    }
}

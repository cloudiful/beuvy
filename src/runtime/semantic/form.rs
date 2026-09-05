use super::{nearest_ancestor, walk_descendants};
use crate::ast::DeclarativeContainerKind;
use crate::runtime::state::{
    DeclarativeContainerSemantic, DeclarativeFormResetMessage, DeclarativeFormSubmitMessage,
};
use crate::value::UiValue;
use beuvy_components::{DatePicker, TimePicker};
use beuvy_runtime::button::{Button, ButtonClickMessage, ButtonType};
use beuvy_runtime::input::{InputField, InputSubmitMessage};
use beuvy_runtime::select::Select;
use bevy::prelude::*;

pub(crate) fn handle_form_button_clicks(
    mut button_clicks: MessageReader<ButtonClickMessage>,
    parents: Query<&ChildOf>,
    semantics: Query<&DeclarativeContainerSemantic>,
    children: Query<&Children>,
    buttons: Query<&Button>,
    mut inputs_mut: Query<&mut InputField, Without<Select>>,
    mut selects_mut: Query<&mut Select, Without<InputField>>,
    date_pickers: Query<&DatePicker>,
    time_pickers: Query<&TimePicker>,
    mut submit_messages: MessageWriter<DeclarativeFormSubmitMessage>,
    mut reset_messages: MessageWriter<DeclarativeFormResetMessage>,
) {
    for click in button_clicks.read() {
        let Ok(button) = buttons.get(click.entity) else {
            continue;
        };
        let Some(form) = nearest_form(click.entity, &parents, &semantics) else {
            continue;
        };
        match button.button_type {
            ButtonType::Submit => {
                submit_messages.write(DeclarativeFormSubmitMessage {
                    entity: form,
                    values: collect_form_values_mut(
                        form,
                        &children,
                        &mut inputs_mut,
                        &mut selects_mut,
                        &date_pickers,
                        &time_pickers,
                    ),
                });
            }
            ButtonType::Reset => {
                reset_form_values(form, &children, &mut inputs_mut, &mut selects_mut);
                reset_messages.write(DeclarativeFormResetMessage { entity: form });
            }
            ButtonType::Button => {}
        }
    }
}

pub(crate) fn handle_form_input_submits(
    mut input_submits: MessageReader<InputSubmitMessage>,
    parents: Query<&ChildOf>,
    semantics: Query<&DeclarativeContainerSemantic>,
    children: Query<&Children>,
    inputs: Query<&InputField, Without<Select>>,
    selects: Query<&Select, Without<InputField>>,
    date_pickers: Query<&DatePicker>,
    time_pickers: Query<&TimePicker>,
    mut submit_messages: MessageWriter<DeclarativeFormSubmitMessage>,
) {
    for submit in input_submits.read() {
        let Some(form) = nearest_form(submit.entity, &parents, &semantics) else {
            continue;
        };
        submit_messages.write(DeclarativeFormSubmitMessage {
            entity: form,
            values: collect_form_values(
                form,
                &children,
                &inputs,
                &selects,
                &date_pickers,
                &time_pickers,
            ),
        });
    }
}

fn nearest_form(
    entity: Entity,
    parents: &Query<&ChildOf>,
    semantics: &Query<&DeclarativeContainerSemantic>,
) -> Option<Entity> {
    nearest_ancestor(entity, parents, |candidate| {
        semantics
            .get(candidate)
            .is_ok_and(|semantic| semantic.kind == DeclarativeContainerKind::Form)
    })
}

fn collect_form_values(
    form: Entity,
    children: &Query<&Children>,
    inputs: &Query<&InputField, Without<Select>>,
    selects: &Query<&Select, Without<InputField>>,
    date_pickers: &Query<&DatePicker>,
    time_pickers: &Query<&TimePicker>,
) -> std::collections::HashMap<String, UiValue> {
    let mut values = std::collections::HashMap::new();
    walk_descendants(form, children, &mut |entity| {
        if let Ok(input) = inputs.get(entity) {
            let value = match input.input_type {
                beuvy_runtime::input::InputType::Checkbox => UiValue::from(input.checked),
                beuvy_runtime::input::InputType::Radio => {
                    if input.checked {
                        UiValue::from(input.value().to_string())
                    } else {
                        return;
                    }
                }
                beuvy_runtime::input::InputType::Number
                | beuvy_runtime::input::InputType::Range => input
                    .numeric_value()
                    .map(UiValue::from)
                    .unwrap_or_else(|| UiValue::from(input.value().to_string())),
                beuvy_runtime::input::InputType::Text
                | beuvy_runtime::input::InputType::Textarea
                | beuvy_runtime::input::InputType::Password => {
                    UiValue::from(input.value().to_string())
                }
            };
            values.insert(input.name.clone(), value);
            return;
        }
        if let Ok(select) = selects.get(entity) {
            values.insert(select.name.clone(), UiValue::from(select.value.clone()));
            return;
        }
        if let Ok(picker) = date_pickers.get(entity) {
            values.insert(
                picker.name.clone(),
                UiValue::from(picker.value.to_iso()),
            );
            return;
        }
        if let Ok(picker) = time_pickers.get(entity) {
            values.insert(
                picker.name.clone(),
                UiValue::from(picker.value.to_iso()),
            );
        }
    });
    values
}

fn collect_form_values_mut(
    form: Entity,
    children: &Query<&Children>,
    inputs: &mut Query<&mut InputField, Without<Select>>,
    selects: &mut Query<&mut Select, Without<InputField>>,
    date_pickers: &Query<&DatePicker>,
    time_pickers: &Query<&TimePicker>,
) -> std::collections::HashMap<String, UiValue> {
    let mut values = std::collections::HashMap::new();
    walk_descendants(form, children, &mut |entity| {
        if let Ok(input) = inputs.get_mut(entity) {
            let value = match input.input_type {
                beuvy_runtime::input::InputType::Checkbox => UiValue::from(input.checked),
                beuvy_runtime::input::InputType::Radio => {
                    if input.checked {
                        UiValue::from(input.value().to_string())
                    } else {
                        return;
                    }
                }
                beuvy_runtime::input::InputType::Number
                | beuvy_runtime::input::InputType::Range => input
                    .numeric_value()
                    .map(UiValue::from)
                    .unwrap_or_else(|| UiValue::from(input.value().to_string())),
                beuvy_runtime::input::InputType::Text
                | beuvy_runtime::input::InputType::Textarea
                | beuvy_runtime::input::InputType::Password => {
                    UiValue::from(input.value().to_string())
                }
            };
            values.insert(input.name.clone(), value);
            return;
        }
        if let Ok(select) = selects.get_mut(entity) {
            values.insert(select.name.clone(), UiValue::from(select.value.clone()));
            return;
        }
        if let Ok(picker) = date_pickers.get(entity) {
            values.insert(
                picker.name.clone(),
                UiValue::from(picker.value.to_iso()),
            );
            return;
        }
        if let Ok(picker) = time_pickers.get(entity) {
            values.insert(
                picker.name.clone(),
                UiValue::from(picker.value.to_iso()),
            );
        }
    });
    values
}

fn reset_form_values(
    form: Entity,
    children: &Query<&Children>,
    inputs: &mut Query<&mut InputField, Without<Select>>,
    selects: &mut Query<&mut Select, Without<InputField>>,
) {
    // Picker reset preserves the current value in this phase: `DatePicker` /
    // `TimePicker` own no initial snapshot (unlike `InputField` /
    // `Select`), so submit still collects them but reset leaves them alone
    // until initial-value tracking lands.
    walk_descendants(form, children, &mut |entity| {
        if let Ok(mut input) = inputs.get_mut(entity) {
            input.reset();
            return;
        }
        if let Ok(mut select) = selects.get_mut(entity) {
            select.value = select.initial_value.clone();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::state::{
        DeclarativeContainerSemantic, DeclarativeFormSubmitMessage,
    };
    use crate::ast::DeclarativeContainerKind;
    use beuvy_components::{CalendarMonth, DateRange, DateValue, TimeRange, TimeStep, TimeValue};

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

    fn test_time_picker(name: &str, iso: &str) -> TimePicker {
        TimePicker {
            name: name.to_string(),
            value: TimeValue::from_iso(iso).expect("valid test time"),
            range: TimeRange::unbounded(),
            step: TimeStep::default(),
            trigger: Entity::PLACEHOLDER,
            panel: Entity::PLACEHOLDER,
            open: false,
        }
    }

    #[test]
    fn form_submit_collects_picker_iso_values() {
        let mut app = App::new();
        app.add_message::<ButtonClickMessage>()
            .add_message::<DeclarativeFormSubmitMessage>()
            .add_message::<DeclarativeFormResetMessage>()
            .add_systems(Update, handle_form_button_clicks);

        let form = app
            .world_mut()
            .spawn(DeclarativeContainerSemantic {
                kind: DeclarativeContainerKind::Form,
                label_for: None,
            })
            .id();
        let button = app
            .world_mut()
            .spawn((
                Button {
                    name: "go".to_string(),
                    button_type: ButtonType::Submit,
                },
                ChildOf(form),
            ))
            .id();
        app.world_mut().spawn((
            test_date_picker("dob", "2024-03-05"),
            ChildOf(form),
        ));
        app.world_mut().spawn((
            test_time_picker("alarm", "09:30"),
            ChildOf(form),
        ));

        app.world_mut().write_message(ButtonClickMessage {
            button: Button {
                name: "go".to_string(),
                button_type: ButtonType::Submit,
            },
            entity: button,
        });
        app.update();

        let messages: Vec<DeclarativeFormSubmitMessage> = app
            .world_mut()
            .resource_mut::<Messages<DeclarativeFormSubmitMessage>>()
            .drain()
            .collect();
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0].values.get("dob"),
            Some(&UiValue::from("2024-03-05"))
        );
        assert_eq!(
            messages[0].values.get("alarm"),
            Some(&UiValue::from("09:30"))
        );
    }
}

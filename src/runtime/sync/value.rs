use super::resolve::{resolve_runtime_condition, resolve_runtime_path};
use crate::ast::{DeclarativeConditionExpr, DeclarativeContainerKind};
use crate::runtime::state::{
    DeclarativeBindingKind, DeclarativeCheckedBinding, DeclarativeContainerSemantic,
    DeclarativeDirtyBindings, DeclarativeDisabledExpr, DeclarativeExplicitDisabled,
    DeclarativeFieldsetState, DeclarativeLocalState, DeclarativeModelBinding,
    DeclarativeRefRects, DeclarativeRootComputedLocals, DeclarativeRootViewModel,
    DeclarativeUiRuntimeValues, DeclarativeValueBinding,
};
use beuvy_components::{
    DatePicker, DatePickerValueChangedMessage, DateValue, TimePicker,
    TimePickerValueChangedMessage, TimeValue,
};
use beuvy_runtime::button::{ButtonLabel, DisabledButton, sync_button_active_state};
use beuvy_runtime::input::{
    DisabledInput, InputField, InputRuntimeValue, InputType, InputValueChangedMessage,
    set_input_value,
};
use beuvy_runtime::text::FontResource;
use beuvy_runtime::{
    Select, SelectValueChangedMessage, selected_option, sync_select_label, trigger_label_entity,
};
use bevy::prelude::*;

pub(crate) fn sync_declarative_field_values(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    font_resource: Res<FontResource>,
    localization: Option<Res<bevy_localization::Localization>>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    button_labels: Query<&ButtonLabel>,
    mut inputs: Query<(
        Entity,
        &DeclarativeValueBinding,
        Option<&DeclarativeCheckedBinding>,
        &mut InputField,
        Has<DisabledInput>,
    )>,
    mut selects: Query<(Entity, &DeclarativeValueBinding, &mut Select)>,
    mut date_pickers: Query<(Entity, &DeclarativeValueBinding, &mut DatePicker)>,
    mut time_pickers: Query<(Entity, &DeclarativeValueBinding, &mut TimePicker)>,
) {
    for entity in dirty.entities(DeclarativeBindingKind::FieldValue) {
        let Ok((entity, binding, checked_binding, mut field, disabled)) = inputs.get_mut(entity) else {
            continue;
        };
        if matches!(field.input_type, InputType::Checkbox) {
            let binding_path = checked_binding
                .map(|binding| binding.0.as_str())
                .unwrap_or(&binding.0);
            if let Some(next_checked) = resolve_runtime_path(
                entity,
                binding_path,
                &parents,
                &local_states,
                &computed,
                &roots,
                &values,
                &ref_rects,
            )
            .and_then(|value| value.bool())
            {
                field.checked = next_checked;
            }
            continue;
        }
        if matches!(field.input_type, InputType::Radio) {
            let binding_path = checked_binding
                .map(|binding| binding.0.as_str())
                .unwrap_or(&binding.0);
            if let Some(next_value) = resolve_runtime_path(
                entity,
                binding_path,
                &parents,
                &local_states,
                &computed,
                &roots,
                &values,
                &ref_rects,
            )
            .and_then(|value| value.text().map(str::to_string))
            {
                field.checked = field.value() == next_value;
            }
            continue;
        }
        let Some(value) = resolve_runtime_path(
            entity,
            &binding.0,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        )
        .and_then(|value| match field.input_type {
            InputType::Text | InputType::Textarea | InputType::Password => {
                value.text().map(str::to_string)
            }
            InputType::Number | InputType::Range => value
                .number()
                .map(|value| value.to_string())
                .or_else(|| value.text().map(str::to_string)),
            InputType::Checkbox | InputType::Radio => None,
        }) else {
            continue;
        };
        match field.input_type {
            InputType::Checkbox => {
                let next = value == "true";
                if field.checked != next {
                    field.checked = next;
                }
            }
            InputType::Radio => {
                let next = field.value() == value;
                if field.checked != next {
                    field.checked = next;
                }
            }
            _ => {
                set_input_value(&mut commands, &font_resource, &mut field, disabled, value);
            }
        }
    }

    for entity in dirty.entities(DeclarativeBindingKind::FieldValue) {
        let Ok((entity, binding, mut select)) = selects.get_mut(entity) else {
            continue;
        };
        let Some(value) = resolve_runtime_path(
            entity,
            &binding.0,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        )
        .and_then(|value| value.text().map(str::to_string)) else {
            continue;
        };
        if select.value == value {
            continue;
        }
        select.value = value;
        if let (Some(localization), Some(label_entity)) = (
            localization.as_deref(),
            trigger_label_entity(&button_labels, &select),
        ) {
            sync_select_label(
                &mut commands,
                Some(localization),
                label_entity,
                selected_option(&select),
                &select.value,
            );
        }
    }

    for entity in dirty.entities(DeclarativeBindingKind::FieldValue) {
        let Ok((entity, binding, mut picker)) = date_pickers.get_mut(entity) else {
            continue;
        };
        let Some(next) = resolve_runtime_path(
            entity,
            &binding.0,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        )
        .and_then(|value| value.text().map(str::to_string))
        .and_then(|raw| DateValue::from_iso(raw.trim()).ok()) else {
            continue;
        };
        let next = picker.range.clamp(next);
        if picker.value != next {
            picker.value = next;
        }
    }

    for entity in dirty.entities(DeclarativeBindingKind::FieldValue) {
        let Ok((entity, binding, mut picker)) = time_pickers.get_mut(entity) else {
            continue;
        };
        let Some(next) = resolve_runtime_path(
            entity,
            &binding.0,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        )
        .and_then(|value| value.text().map(str::to_string))
        .and_then(|raw| TimeValue::from_iso(raw.trim()).ok()) else {
            continue;
        };
        let next = picker.range.clamp(next);
        if picker.value != next {
            picker.value = next;
        }
    }
}

pub(crate) fn write_input_values_to_runtime_store(
    mut input_changes: MessageReader<InputValueChangedMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    bindings: Query<
        (&DeclarativeValueBinding, &InputField),
        (With<InputField>, With<DeclarativeModelBinding>),
    >,
) {
    for change in input_changes.read() {
        let Ok((binding, _field)) = bindings.get(change.entity) else {
            continue;
        };
        match &change.runtime_value {
            InputRuntimeValue::Text(value) => values.set(binding.0.clone(), value.clone()),
            InputRuntimeValue::Bool(value) => values.set(binding.0.clone(), *value),
            InputRuntimeValue::Number(value) => values.set(binding.0.clone(), *value),
        }
    }
}

pub(crate) fn write_select_values_to_runtime_store(
    mut select_changes: MessageReader<SelectValueChangedMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    bindings: Query<&DeclarativeValueBinding, (With<Select>, With<DeclarativeModelBinding>)>,
) {
    for change in select_changes.read() {
        let Ok(binding) = bindings.get(change.entity) else {
            continue;
        };
        values.set(binding.0.clone(), change.value.clone());
    }
}

pub(crate) fn write_date_picker_values_to_runtime_store(
    mut changes: MessageReader<DatePickerValueChangedMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    bindings: Query<&DeclarativeValueBinding, (With<DatePicker>, With<DeclarativeModelBinding>)>,
) {
    for change in changes.read() {
        let Ok(binding) = bindings.get(change.entity) else {
            continue;
        };
        values.set(binding.0.clone(), change.value.to_iso());
    }
}

pub(crate) fn write_time_picker_values_to_runtime_store(
    mut changes: MessageReader<TimePickerValueChangedMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    bindings: Query<&DeclarativeValueBinding, (With<TimePicker>, With<DeclarativeModelBinding>)>,
) {
    for change in changes.read() {
        let Ok(binding) = bindings.get(change.entity) else {
            continue;
        };
        values.set(binding.0.clone(), change.value.to_iso());
    }
}

/// Reconciles declarative `disabled` state onto date/time picker triggers.
///
/// Picker roots carry `DeclarativeExplicitDisabled` / `DeclarativeDisabledExpr`
/// from spawn, but the trigger `Button` is built later by `beuvy-components`,
/// so the existing `sync_declarative_disabled*` systems (which target the
/// declarative entity itself) cannot reach it. This system mirrors their
/// semantics — explicit flag, runtime condition, disabled-fieldset ancestry —
/// onto both the root marker (read by label handling) and the trigger
/// `(DisabledButton, UiDisabled)` pair (read by the runtime button click
/// observer, which then emits no `ButtonClickMessage`, so the picker cannot
/// open). Disabling also closes an open picker, mirroring the select pattern;
/// enabling never auto-opens.
///
/// Lives here instead of `sync/disabled.rs` only because that module is
/// outside this repair scope; the effective-disabled logic intentionally
/// mirrors it.
pub(crate) fn sync_declarative_picker_disabled(
    mut commands: Commands,
    values: Res<DeclarativeUiRuntimeValues>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    semantics: Query<&DeclarativeContainerSemantic>,
    fieldsets: Query<&DeclarativeFieldsetState>,
    mut date_pickers: Query<(
        Entity,
        &DeclarativeExplicitDisabled,
        Option<&DeclarativeDisabledExpr>,
        &mut DatePicker,
        Has<DisabledButton>,
    )>,
    mut time_pickers: Query<(
        Entity,
        &DeclarativeExplicitDisabled,
        Option<&DeclarativeDisabledExpr>,
        &mut TimePicker,
        Has<DisabledButton>,
    )>,
    triggers: Query<Has<DisabledButton>>,
    mut panel_nodes: Query<&mut Node>,
) {
    // Full scan (not dirty-driven): pickers are rare, and this also covers the
    // static initial state plus triggers built after the declarative spawn.
    // Steady-state iterations are no-ops so reconciled pickers emit no writes.
    for (entity, explicit, binding, mut picker, root_disabled) in &mut date_pickers {
        let next = picker_effective_disabled(
            entity,
            explicit.0,
            binding.map(|value| &value.0),
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
            &semantics,
            &fieldsets,
        );
        if root_disabled == next
            && triggers.get(picker.trigger).unwrap_or(false) == next
            && (!next || !picker.open)
        {
            continue;
        }
        let (trigger, panel) = (picker.trigger, picker.panel);
        apply_picker_disabled(
            &mut commands,
            entity,
            trigger,
            panel,
            &mut picker.open,
            next,
            &triggers,
            &mut panel_nodes,
        );
    }
    for (entity, explicit, binding, mut picker, root_disabled) in &mut time_pickers {
        let next = picker_effective_disabled(
            entity,
            explicit.0,
            binding.map(|value| &value.0),
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
            &semantics,
            &fieldsets,
        );
        if root_disabled == next
            && triggers.get(picker.trigger).unwrap_or(false) == next
            && (!next || !picker.open)
        {
            continue;
        }
        let (trigger, panel) = (picker.trigger, picker.panel);
        apply_picker_disabled(
            &mut commands,
            entity,
            trigger,
            panel,
            &mut picker.open,
            next,
            &triggers,
            &mut panel_nodes,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_picker_disabled(
    commands: &mut Commands,
    root: Entity,
    trigger: Entity,
    panel: Entity,
    open: &mut bool,
    disabled: bool,
    triggers: &Query<Has<DisabledButton>>,
    panel_nodes: &mut Query<&mut Node>,
) {
    if disabled && *open {
        *open = false;
    }
    if let Ok(mut root_commands) = commands.get_entity(root) {
        if disabled {
            root_commands.try_insert(DisabledButton);
        } else {
            root_commands.try_remove::<DisabledButton>();
        }
    }
    // The trigger may not exist yet (builder not yet materialized); the root
    // marker still records the state and reconciliation retries each frame.
    let trigger_disabled = triggers.get(trigger).unwrap_or(false);
    if trigger_disabled != disabled
        && let Ok(mut trigger_commands) = commands.get_entity(trigger)
    {
        if disabled {
            trigger_commands
                .try_insert((DisabledButton, beuvy_runtime::interaction_style::UiDisabled));
        } else {
            trigger_commands
                .try_remove::<DisabledButton>()
                .try_remove::<beuvy_runtime::interaction_style::UiDisabled>();
        }
    }
    if disabled {
        if let Ok(mut node) = panel_nodes.get_mut(panel) {
            node.display = Display::None;
        }
        sync_button_active_state(commands, trigger, false);
    }
}

fn picker_effective_disabled(
    entity: Entity,
    explicit_disabled: bool,
    disabled_expr: Option<&DeclarativeConditionExpr>,
    parents: &Query<&ChildOf>,
    local_states: &Query<&DeclarativeLocalState>,
    computed: &Query<&DeclarativeRootComputedLocals>,
    roots: &Query<&DeclarativeRootViewModel>,
    values: &DeclarativeUiRuntimeValues,
    ref_rects: &DeclarativeRefRects,
    semantics: &Query<&DeclarativeContainerSemantic>,
    fieldsets: &Query<&DeclarativeFieldsetState>,
) -> bool {
    explicit_disabled
        || disabled_expr.is_some_and(|expr| {
            resolve_runtime_condition(
                entity,
                expr,
                parents,
                local_states,
                computed,
                roots,
                values,
                ref_rects,
            )
        })
        || picker_ancestor_fieldset_disabled(entity, parents, semantics, fieldsets)
}

fn picker_ancestor_fieldset_disabled(
    mut entity: Entity,
    parents: &Query<&ChildOf>,
    semantics: &Query<&DeclarativeContainerSemantic>,
    fieldsets: &Query<&DeclarativeFieldsetState>,
) -> bool {
    while let Ok(parent) = parents.get(entity) {
        entity = parent.parent();
        if semantics
            .get(entity)
            .is_ok_and(|semantic| semantic.kind == DeclarativeContainerKind::Fieldset)
            && fieldsets
                .get(entity)
                .is_ok_and(|fieldset| fieldset.resolved_disabled)
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::state::{
        DeclarativeBindingDeps, DeclarativeDependencyIndex,
    };
    use crate::value::UiValue;
    use beuvy_components::{CalendarMonth, DateRange};

    fn test_date_picker(value: &str) -> DatePicker {
        let parsed = DateValue::from_iso(value).expect("valid test date");
        DatePicker {
            name: "dob".to_string(),
            value: parsed,
            range: DateRange::unbounded(),
            visible_month: CalendarMonth::new(parsed.year(), parsed.month())
                .expect("valid test month"),
            trigger: Entity::PLACEHOLDER,
            panel: Entity::PLACEHOLDER,
            open: false,
        }
    }

    fn test_time_picker(value: &str) -> TimePicker {
        use beuvy_components::{TimeRange, TimeStep};
        TimePicker {
            name: "alarm".to_string(),
            value: TimeValue::from_iso(value).expect("valid test time"),
            range: TimeRange::unbounded(),
            step: TimeStep::default(),
            trigger: Entity::PLACEHOLDER,
            panel: Entity::PLACEHOLDER,
            open: false,
        }
    }

    #[test]
    fn date_picker_field_value_sync_updates_from_runtime_store() {
        let mut app = App::new();
        app.insert_resource(DeclarativeUiRuntimeValues::default())
            .init_resource::<DeclarativeRefRects>()
            .insert_resource(FontResource::default())
            .add_systems(Update, sync_declarative_field_values);
        app.init_resource::<DeclarativeDependencyIndex>()
            .init_resource::<DeclarativeDirtyBindings>();

        let entity = app
            .world_mut()
            .spawn((
                test_date_picker("2024-01-01"),
                DeclarativeValueBinding("form.dob".to_string()),
                DeclarativeModelBinding,
                DeclarativeRootViewModel(UiValue::object([(
                    "form",
                    UiValue::object([("dob", UiValue::from("2024-02-29"))]),
                )])),
                DeclarativeBindingDeps::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<DeclarativeDirtyBindings>()
            .mark(DeclarativeBindingKind::FieldValue, entity);

        app.update();

        assert_eq!(
            app.world()
                .get::<DatePicker>(entity)
                .map(|picker| picker.value.to_iso()),
            Some("2024-02-29".to_string())
        );
    }

    #[test]
    fn date_picker_field_value_sync_ignores_invalid_text() {
        let mut app = App::new();
        app.insert_resource(DeclarativeUiRuntimeValues::default())
            .init_resource::<DeclarativeRefRects>()
            .insert_resource(FontResource::default())
            .add_systems(Update, sync_declarative_field_values);
        app.init_resource::<DeclarativeDependencyIndex>()
            .init_resource::<DeclarativeDirtyBindings>();

        let entity = app
            .world_mut()
            .spawn((
                test_date_picker("2024-01-15"),
                DeclarativeValueBinding("form.dob".to_string()),
                DeclarativeRootViewModel(UiValue::object([(
                    "form",
                    UiValue::object([("dob", UiValue::from("bogus"))]),
                )])),
                DeclarativeBindingDeps::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<DeclarativeDirtyBindings>()
            .mark(DeclarativeBindingKind::FieldValue, entity);

        app.update();

        assert_eq!(
            app.world()
                .get::<DatePicker>(entity)
                .map(|picker| picker.value.to_iso()),
            Some("2024-01-15".to_string())
        );
    }

    #[test]
    fn time_picker_field_value_sync_updates_from_runtime_store() {
        let mut app = App::new();
        app.insert_resource(DeclarativeUiRuntimeValues::default())
            .init_resource::<DeclarativeRefRects>()
            .insert_resource(FontResource::default())
            .add_systems(Update, sync_declarative_field_values);
        app.init_resource::<DeclarativeDependencyIndex>()
            .init_resource::<DeclarativeDirtyBindings>();

        let entity = app
            .world_mut()
            .spawn((
                test_time_picker("09:00"),
                DeclarativeValueBinding("form.alarm".to_string()),
                DeclarativeRootViewModel(UiValue::object([(
                    "form",
                    UiValue::object([("alarm", UiValue::from("10:30"))]),
                )])),
                DeclarativeBindingDeps::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<DeclarativeDirtyBindings>()
            .mark(DeclarativeBindingKind::FieldValue, entity);

        app.update();

        assert_eq!(
            app.world()
                .get::<TimePicker>(entity)
                .map(|picker| picker.value.to_iso()),
            Some("10:30".to_string())
        );
    }

    #[test]
    fn date_picker_v_model_writes_typed_message_to_runtime_store() {
        let mut app = App::new();
        app.init_resource::<DeclarativeUiRuntimeValues>()
            .add_message::<DatePickerValueChangedMessage>()
            .add_systems(Update, write_date_picker_values_to_runtime_store);

        let entity = app
            .world_mut()
            .spawn((
                test_date_picker("2024-01-01"),
                DeclarativeValueBinding("form.dob".to_string()),
                DeclarativeModelBinding,
            ))
            .id();

        app.world_mut().write_message(DatePickerValueChangedMessage {
            entity,
            name: "dob".to_string(),
            value: DateValue::from_iso("2024-03-05").expect("valid date"),
        });
        app.update();

        assert_eq!(
            app.world()
                .resource::<DeclarativeUiRuntimeValues>()
                .get("form.dob"),
            Some(&UiValue::from("2024-03-05"))
        );
    }

    #[test]
    fn date_picker_without_v_model_does_not_write_to_runtime_store() {
        let mut app = App::new();
        app.init_resource::<DeclarativeUiRuntimeValues>()
            .add_message::<DatePickerValueChangedMessage>()
            .add_systems(Update, write_date_picker_values_to_runtime_store);

        let entity = app
            .world_mut()
            .spawn((
                test_date_picker("2024-01-01"),
                DeclarativeValueBinding("form.dob".to_string()),
            ))
            .id();

        app.world_mut().write_message(DatePickerValueChangedMessage {
            entity,
            name: "dob".to_string(),
            value: DateValue::from_iso("2024-03-05").expect("valid date"),
        });
        app.update();

        assert!(
            app.world()
                .resource::<DeclarativeUiRuntimeValues>()
                .get("form.dob")
                .is_none()
        );
    }

    #[test]
    fn time_picker_v_model_writes_typed_message_to_runtime_store() {
        let mut app = App::new();
        app.init_resource::<DeclarativeUiRuntimeValues>()
            .add_message::<TimePickerValueChangedMessage>()
            .add_systems(Update, write_time_picker_values_to_runtime_store);

        let entity = app
            .world_mut()
            .spawn((
                test_time_picker("09:00"),
                DeclarativeValueBinding("form.alarm".to_string()),
                DeclarativeModelBinding,
            ))
            .id();

        app.world_mut().write_message(TimePickerValueChangedMessage {
            entity,
            name: "alarm".to_string(),
            value: TimeValue::from_iso("10:30").expect("valid time"),
        });
        app.update();

        assert_eq!(
            app.world()
                .resource::<DeclarativeUiRuntimeValues>()
                .get("form.alarm"),
            Some(&UiValue::from("10:30"))
        );
    }

    fn test_built_date_picker(
        world: &mut World,
        name: &str,
        iso: &str,
        open: bool,
    ) -> (Entity, Entity, Entity) {
        let trigger = world.spawn_empty().id();
        let panel = world.spawn(Node::default()).id();
        let value = DateValue::from_iso(iso).expect("valid test date");
        let root = world
            .spawn(DatePicker {
                name: name.to_string(),
                value,
                range: DateRange::unbounded(),
                visible_month: CalendarMonth::new(value.year(), value.month())
                    .expect("valid test month"),
                trigger,
                panel,
                open,
            })
            .id();
        (root, trigger, panel)
    }

    fn init_picker_disabled_app(app: &mut App) {
        app.insert_resource(DeclarativeUiRuntimeValues::default())
            .init_resource::<DeclarativeRefRects>()
            .add_systems(Update, sync_declarative_picker_disabled);
    }

    #[test]
    fn static_disabled_picker_disables_trigger_and_closes() {
        let mut app = App::new();
        init_picker_disabled_app(&mut app);

        let (root, trigger, panel) =
            test_built_date_picker(app.world_mut(), "dob", "2024-01-15", true);
        app.world_mut()
            .entity_mut(root)
            .insert(DeclarativeExplicitDisabled(true));

        app.update();

        assert!(
            app.world().get::<DisabledButton>(trigger).is_some(),
            "disabled picker trigger must carry DisabledButton"
        );
        assert!(
            app.world()
                .get::<beuvy_runtime::interaction_style::UiDisabled>(trigger)
                .is_some(),
            "disabled picker trigger must carry UiDisabled visuals"
        );
        assert!(
            app.world().get::<DisabledButton>(root).is_some(),
            "disabled picker root must carry the DisabledButton marker"
        );
        assert!(
            !app.world()
                .get::<DatePicker>(root)
                .expect("picker")
                .open,
            "disabling must close an open picker"
        );
        assert_eq!(
            app.world().get::<Node>(panel).expect("panel").display,
            Display::None,
            "disabling must hide the picker panel"
        );
    }

    #[test]
    fn static_disabled_time_picker_disables_trigger_and_closes() {
        use beuvy_components::{TimeRange, TimeStep};
        let mut app = App::new();
        init_picker_disabled_app(&mut app);

        let trigger = app.world_mut().spawn_empty().id();
        let panel = app.world_mut().spawn(Node::default()).id();
        let root = app
            .world_mut()
            .spawn((
                TimePicker {
                    name: "alarm".to_string(),
                    value: TimeValue::from_iso("09:30").expect("valid test time"),
                    range: TimeRange::unbounded(),
                    step: TimeStep::default(),
                    trigger,
                    panel,
                    open: true,
                },
                DeclarativeExplicitDisabled(true),
            ))
            .id();

        app.update();

        assert!(
            app.world().get::<DisabledButton>(trigger).is_some(),
            "disabled time trigger must carry DisabledButton"
        );
        assert!(
            !app.world()
                .get::<TimePicker>(root)
                .expect("picker")
                .open,
            "disabling must close an open time picker"
        );
        assert_eq!(
            app.world().get::<Node>(panel).expect("panel").display,
            Display::None,
        );
    }

    #[test]
    fn enabled_picker_clears_trigger_disabled_and_keeps_open() {
        let mut app = App::new();
        init_picker_disabled_app(&mut app);

        let (root, trigger, _) =
            test_built_date_picker(app.world_mut(), "dob", "2024-01-15", true);
        app.world_mut().entity_mut(root).insert((
            DeclarativeExplicitDisabled(false),
            DisabledButton,
        ));
        app.world_mut().entity_mut(trigger).insert((
            DisabledButton,
            beuvy_runtime::interaction_style::UiDisabled,
        ));

        app.update();

        assert!(
            app.world().get::<DisabledButton>(trigger).is_none(),
            "enabling must remove DisabledButton from the trigger"
        );
        assert!(
            app.world().get::<DisabledButton>(root).is_none(),
            "enabling must remove the root disabled marker"
        );
        assert!(
            app.world()
                .get::<DatePicker>(root)
                .expect("picker")
                .open,
            "enabling must not close an open picker"
        );
    }

    #[test]
    fn expression_disabled_picker_resyncs_both_ways() {
        let mut app = App::new();
        init_picker_disabled_app(&mut app);

        let (root, trigger, _) =
            test_built_date_picker(app.world_mut(), "dob", "2024-01-15", false);
        app.world_mut().entity_mut(root).insert((
            DeclarativeExplicitDisabled(false),
            DeclarativeDisabledExpr(DeclarativeConditionExpr::Binding(
                "form.locked".to_string(),
            )),
            DeclarativeRootViewModel(UiValue::object([(
                "form",
                UiValue::object([("locked", UiValue::from(true))]),
            )])),
        ));

        app.update();
        assert!(
            app.world().get::<DisabledButton>(trigger).is_some(),
            "true disabled expression must disable the trigger"
        );

        app.world_mut()
            .get_mut::<DeclarativeRootViewModel>(root)
            .expect("root view model")
            .0 = UiValue::object([(
            "form",
            UiValue::object([("locked", UiValue::from(false))]),
        )]);
        app.update();
        assert!(
            app.world().get::<DisabledButton>(trigger).is_none(),
            "false disabled expression must re-enable the trigger"
        );
    }
}

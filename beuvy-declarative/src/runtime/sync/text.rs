use super::resolve::resolve_runtime_path_with_extra_locals;
use crate::ast::{DeclarativeConditionExpr, DeclarativeSelectOption, DeclarativeUiTextContent};
use crate::runtime::state::{
    DeclarativeBindingKind, DeclarativeDirtyBindings, DeclarativeLocalState, DeclarativeRefRects,
    DeclarativeResolvedSelectOption, DeclarativeResolvedText, DeclarativeRootComputedLocals,
    DeclarativeRootViewModel, DeclarativeSelectBindingState, DeclarativeSelectTextBindings,
    DeclarativeTextBinding, DeclarativeTextBindingState, DeclarativeUiRuntimeValues,
};
use crate::runtime::text::{ResolvedTextContent, resolve_text_content};
use crate::value::UiValue;
use beuvy_runtime::Select;
use beuvy_runtime::button::ButtonLabel;
use beuvy_runtime::link::LinkLabel;
use beuvy_runtime::select::SelectOptionState;
use beuvy_runtime::text::{
    LocalizedText, LocalizedTextFormat, set_localized_text, set_localized_text_format,
    set_plain_text,
};
use bevy::prelude::*;
use bevy_localization::Localization;
use std::collections::HashMap;

pub(crate) fn sync_declarative_text_bindings(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    localization: Option<Res<Localization>>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    current_text: Query<(
        Option<&Text>,
        Option<&LocalizedText>,
        Option<&LocalizedTextFormat>,
    )>,
    text_entities: Query<Entity, (With<DeclarativeTextBinding>, With<Text>)>,
    bindings: Query<&DeclarativeTextBinding>,
    mut states: Query<&mut DeclarativeTextBindingState>,
) {
    let localization = localization.as_deref();

    for entity in dirty.entities(DeclarativeBindingKind::Text) {
        let Ok(binding) = bindings.get(entity) else {
            continue;
        };
        let content = binding.0.clone();

        if !text_entities.contains(entity) {
            continue;
        }

        let resolved = resolve_bound_text(
            entity,
            &content,
            None,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        );
        let snapshot = resolved_text_snapshot(&resolved);
        if states.get(entity).ok().as_deref().map(|state| &state.last)
            == Some(&Some(snapshot.clone()))
        {
            continue;
        }

        sync_label_entity(
            &mut commands,
            localization,
            entity,
            &resolved,
            &current_text,
        );
        if let Ok(mut state) = states.get_mut(entity) {
            state.last = Some(snapshot);
        } else {
            commands.entity(entity).insert(DeclarativeTextBindingState {
                last: Some(snapshot),
            });
        }
    }
}

pub(crate) fn sync_declarative_button_text_bindings(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    localization: Option<Res<Localization>>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    button_labels: Query<&ButtonLabel>,
    current_text: Query<(
        Option<&Text>,
        Option<&LocalizedText>,
        Option<&LocalizedTextFormat>,
    )>,
    button_entities: Query<
        Entity,
        (
            With<DeclarativeTextBinding>,
            With<ButtonLabel>,
            Without<Text>,
        ),
    >,
    bindings: Query<&DeclarativeTextBinding>,
    mut states: Query<&mut DeclarativeTextBindingState>,
) {
    let localization = localization.as_deref();
    for entity in dirty.entities(DeclarativeBindingKind::Text) {
        if !button_entities.contains(entity) {
            continue;
        }
        let Ok(binding) = bindings.get(entity) else {
            continue;
        };
        let Ok(label) = button_labels.get(entity) else {
            continue;
        };
        let content = binding.0.clone();
        let resolved = resolve_bound_text(
            entity,
            &content,
            None,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        );
        let snapshot = resolved_text_snapshot(&resolved);
        if states.get(entity).ok().as_deref().map(|state| &state.last)
            == Some(&Some(snapshot.clone()))
        {
            continue;
        }
        sync_label_entity(
            &mut commands,
            localization,
            label.entity,
            &resolved,
            &current_text,
        );
        if let Ok(mut state) = states.get_mut(entity) {
            state.last = Some(snapshot);
        } else {
            commands.entity(entity).insert(DeclarativeTextBindingState {
                last: Some(snapshot),
            });
        }
    }
}

pub(crate) fn sync_declarative_link_text_bindings(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    localization: Option<Res<Localization>>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    link_labels: Query<&LinkLabel>,
    current_text: Query<(
        Option<&Text>,
        Option<&LocalizedText>,
        Option<&LocalizedTextFormat>,
    )>,
    link_entities: Query<Entity, (With<DeclarativeTextBinding>, With<LinkLabel>, Without<Text>)>,
    bindings: Query<&DeclarativeTextBinding>,
    mut states: Query<&mut DeclarativeTextBindingState>,
) {
    let localization = localization.as_deref();
    for entity in dirty.entities(DeclarativeBindingKind::Text) {
        if !link_entities.contains(entity) {
            continue;
        }
        let Ok(binding) = bindings.get(entity) else {
            continue;
        };
        let Ok(label) = link_labels.get(entity) else {
            continue;
        };
        let content = binding.0.clone();
        let resolved = resolve_bound_text(
            entity,
            &content,
            None,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        );
        let snapshot = resolved_text_snapshot(&resolved);
        if states.get(entity).ok().as_deref().map(|state| &state.last)
            == Some(&Some(snapshot.clone()))
        {
            continue;
        }
        sync_label_entity(
            &mut commands,
            localization,
            label.entity,
            &resolved,
            &current_text,
        );
        if let Ok(mut state) = states.get_mut(entity) {
            state.last = Some(snapshot);
        } else {
            commands.entity(entity).insert(DeclarativeTextBindingState {
                last: Some(snapshot),
            });
        }
    }
}

pub(crate) fn sync_declarative_select_bindings(
    mut commands: Commands,
    dirty: Res<DeclarativeDirtyBindings>,
    values: Res<DeclarativeUiRuntimeValues>,
    localization: Option<Res<Localization>>,
    parents: Query<&ChildOf>,
    local_states: Query<&DeclarativeLocalState>,
    computed: Query<&DeclarativeRootComputedLocals>,
    roots: Query<&DeclarativeRootViewModel>,
    ref_rects: Res<DeclarativeRefRects>,
    button_labels: Query<&ButtonLabel>,
    current_text: Query<(
        Option<&Text>,
        Option<&LocalizedText>,
        Option<&LocalizedTextFormat>,
    )>,
    mut selects: Query<(
        Entity,
        &DeclarativeSelectTextBindings,
        &mut Select,
        Option<&mut DeclarativeSelectBindingState>,
    )>,
) {
    let localization = localization.as_deref();

    for entity in dirty.entities(DeclarativeBindingKind::Select) {
        let Ok((entity, bindings, mut select, state)) = selects.get_mut(entity) else {
            continue;
        };
        let options_spec = bindings.0.clone();

        let rebuilt_options = rebuild_select_options(
            entity,
            &options_spec,
            &parents,
            &local_states,
            &computed,
            &roots,
            &values,
            &ref_rects,
        );
        let snapshot = rebuilt_options
            .iter()
            .map(|option| option.snapshot.clone())
            .collect::<Vec<_>>();

        let structure_unchanged = select.options.len() == rebuilt_options.len()
            && select
                .options
                .iter()
                .zip(rebuilt_options.iter())
                .all(|(current, rebuilt)| {
                    current.value == rebuilt.snapshot.value
                        && current.disabled == rebuilt.snapshot.disabled
                });

        if structure_unchanged {
            for (current, rebuilt) in select.options.iter_mut().zip(rebuilt_options.iter()) {
                current.text = rebuilt.text.clone();
                current.localized_text = rebuilt.localized_text;
                current.localized_text_format = rebuilt.localized_text_format.clone();
                current.disabled = rebuilt.snapshot.disabled;
                if let Ok(label) = button_labels.get(current.entity) {
                    sync_label_entity(
                        &mut commands,
                        localization,
                        label.entity,
                        &rebuilt.resolved,
                        &current_text,
                    );
                }
            }
        } else {
            select.value = next_select_value(&select, &snapshot);
            beuvy_runtime::select::replace_select_options(
                &mut commands,
                entity,
                &mut select,
                rebuilt_options
                    .iter()
                    .map(|option| option.runtime_option.clone()),
            );
        }

        if let Ok(trigger_label) = button_labels.get(select.trigger) {
            let selected = select
                .options
                .iter()
                .find(|option| option.value == select.value)
                .map(option_resolved_content)
                .unwrap_or_else(|| ResolvedTextContent::Plain(select.value.clone()));
            sync_label_entity(
                &mut commands,
                localization,
                trigger_label.entity,
                &selected,
                &current_text,
            );
        }

        if let Some(mut state) = state {
            state.last = snapshot;
        } else {
            commands
                .entity(entity)
                .insert(DeclarativeSelectBindingState { last: snapshot });
        }
    }
}

fn rebuild_select_options(
    entity: Entity,
    options: &[DeclarativeSelectOption],
    parents: &Query<&ChildOf>,
    local_states: &Query<&DeclarativeLocalState>,
    computed: &Query<&DeclarativeRootComputedLocals>,
    roots: &Query<&DeclarativeRootViewModel>,
    values: &DeclarativeUiRuntimeValues,
    ref_rects: &DeclarativeRefRects,
) -> Vec<RebuiltSelectOption> {
    let mut rebuilt = Vec::new();
    for option in options {
        if let Some(repeat) = &option.repeat {
            let Some(items) = resolve_runtime_path_with_extra_locals(
                entity,
                &repeat.source,
                None,
                parents,
                local_states,
                computed,
                roots,
                values,
                ref_rects,
                &mut Vec::new(),
            )
            .and_then(|value| value.list_items().map(|items| items.to_vec())) else {
                continue;
            };
            for (index, item) in items.into_iter().enumerate() {
                let mut locals = HashMap::from([(repeat.item_alias.clone(), item)]);
                if let Some(index_alias) = &repeat.index_alias {
                    locals.insert(index_alias.clone(), UiValue::from(index));
                }
                if !option_condition_matches(
                    entity,
                    &option.conditional,
                    &locals,
                    parents,
                    local_states,
                    computed,
                    roots,
                    values,
                    ref_rects,
                ) {
                    continue;
                }
                rebuilt.push(rebuild_select_option(
                    entity,
                    option,
                    option.selected,
                    Some(&locals),
                    parents,
                    local_states,
                    computed,
                    roots,
                    values,
                    ref_rects,
                ));
            }
            continue;
        }

        if option_condition_matches(
            entity,
            &option.conditional,
            &HashMap::new(),
            parents,
            local_states,
            computed,
            roots,
            values,
            ref_rects,
        ) {
            rebuilt.push(rebuild_select_option(
                entity,
                option,
                option.selected,
                None,
                parents,
                local_states,
                computed,
                roots,
                values,
                ref_rects,
            ));
        }
    }
    rebuilt
}

fn rebuild_select_option(
    entity: Entity,
    option: &DeclarativeSelectOption,
    selected: bool,
    extra_locals: Option<&HashMap<String, UiValue>>,
    parents: &Query<&ChildOf>,
    local_states: &Query<&DeclarativeLocalState>,
    computed: &Query<&DeclarativeRootComputedLocals>,
    roots: &Query<&DeclarativeRootViewModel>,
    values: &DeclarativeUiRuntimeValues,
    ref_rects: &DeclarativeRefRects,
) -> RebuiltSelectOption {
    let resolved = resolve_bound_text(
        entity,
        &option.content,
        extra_locals,
        parents,
        local_states,
        computed,
        roots,
        values,
        ref_rects,
    );
    let (text, localized_text, localized_text_format) = option_text_parts(&resolved);
    let value = option
        .value_binding
        .as_deref()
        .and_then(|path| {
            resolve_runtime_path_with_extra_locals(
                entity,
                path,
                extra_locals,
                parents,
                local_states,
                computed,
                roots,
                values,
                ref_rects,
                &mut Vec::new(),
            )
            .and_then(ui_value_to_string)
        })
        .or_else(|| option.value.clone())
        .unwrap_or_else(|| text.clone());
    let disabled = option
        .disabled_expr
        .as_ref()
        .map_or(option.disabled, |expr| {
            option_condition_matches(
                entity,
                &crate::DeclarativeConditional::If(expr.clone()),
                extra_locals.unwrap_or(&HashMap::new()),
                parents,
                local_states,
                computed,
                roots,
                values,
                ref_rects,
            )
        });

    RebuiltSelectOption {
        resolved: resolved.clone(),
        text: text.clone(),
        localized_text,
        localized_text_format: localized_text_format.clone(),
        snapshot: DeclarativeResolvedSelectOption {
            value: value.clone(),
            text: resolved_text_snapshot(&resolved),
            disabled,
            selected,
        },
        runtime_option: beuvy_runtime::AddSelectOption {
            name: String::new(),
            value,
            text,
            localized_text,
            localized_text_format,
            disabled,
        },
    }
}

fn option_condition_matches(
    entity: Entity,
    condition: &crate::DeclarativeConditional,
    extra_locals: &HashMap<String, UiValue>,
    parents: &Query<&ChildOf>,
    local_states: &Query<&DeclarativeLocalState>,
    computed: &Query<&DeclarativeRootComputedLocals>,
    roots: &Query<&DeclarativeRootViewModel>,
    values: &DeclarativeUiRuntimeValues,
    ref_rects: &DeclarativeRefRects,
) -> bool {
    match condition {
        crate::DeclarativeConditional::Always | crate::DeclarativeConditional::Else => true,
        crate::DeclarativeConditional::If(expr) | crate::DeclarativeConditional::ElseIf(expr) => {
            match expr {
                DeclarativeConditionExpr::Binding(path) => resolve_runtime_path_with_extra_locals(
                    entity,
                    path,
                    Some(extra_locals),
                    parents,
                    local_states,
                    computed,
                    roots,
                    values,
                    ref_rects,
                    &mut Vec::new(),
                )
                .and_then(|value| value.bool())
                .unwrap_or(false),
                DeclarativeConditionExpr::Equals { name, value } => {
                    resolve_runtime_path_with_extra_locals(
                        entity,
                        name,
                        Some(extra_locals),
                        parents,
                        local_states,
                        computed,
                        roots,
                        values,
                        ref_rects,
                        &mut Vec::new(),
                    )
                    .is_some_and(|candidate| candidate == UiValue::from_literal(value))
                }
            }
        }
    }
}

fn resolve_bound_text(
    entity: Entity,
    content: &DeclarativeUiTextContent,
    extra_locals: Option<&HashMap<String, UiValue>>,
    parents: &Query<&ChildOf>,
    local_states: &Query<&DeclarativeLocalState>,
    computed: &Query<&DeclarativeRootComputedLocals>,
    roots: &Query<&DeclarativeRootViewModel>,
    values: &DeclarativeUiRuntimeValues,
    ref_rects: &DeclarativeRefRects,
) -> ResolvedTextContent {
    resolve_text_content(content, |path| {
        resolve_runtime_path_with_extra_locals(
            entity,
            path,
            extra_locals,
            parents,
            local_states,
            computed,
            roots,
            values,
            ref_rects,
            &mut Vec::new(),
        )
        .and_then(ui_value_to_string)
    })
}

fn sync_label_entity(
    commands: &mut Commands,
    localization: Option<&Localization>,
    entity: Entity,
    resolved: &ResolvedTextContent,
    current_text: &Query<(
        Option<&Text>,
        Option<&LocalizedText>,
        Option<&LocalizedTextFormat>,
    )>,
) {
    let Ok((text, localized, localized_format)) = current_text.get(entity) else {
        return;
    };
    match resolved {
        ResolvedTextContent::Plain(value) => {
            if text.map(|text| text.0.as_str()) == Some(value.as_str())
                && localized.is_none()
                && localized_format.is_none()
            {
                return;
            }
            set_plain_text(commands, entity, value.clone());
        }
        ResolvedTextContent::Localized(key) => {
            let Some(localization) = localization else {
                return;
            };
            if localized.map(|value| value.key) == Some(*key) && localized_format.is_none() {
                return;
            }
            set_localized_text(commands, entity, localization, *key);
        }
        ResolvedTextContent::LocalizedFormat(format) => {
            let Some(localization) = localization else {
                return;
            };
            if localized_format == Some(format) {
                return;
            }
            set_localized_text_format(commands, entity, localization, format.clone());
        }
    }
}

fn option_text_parts(
    resolved: &ResolvedTextContent,
) -> (
    String,
    Option<bevy_localization::TextKey>,
    Option<LocalizedTextFormat>,
) {
    match resolved {
        ResolvedTextContent::Plain(text) => (text.clone(), None, None),
        ResolvedTextContent::Localized(key) => (String::new(), Some(*key), None),
        ResolvedTextContent::LocalizedFormat(format) => (String::new(), None, Some(format.clone())),
    }
}

fn option_resolved_content(option: &SelectOptionState) -> ResolvedTextContent {
    if let Some(format) = option.localized_text_format.clone() {
        return ResolvedTextContent::LocalizedFormat(format);
    }
    if let Some(key) = option.localized_text {
        return ResolvedTextContent::Localized(key);
    }
    ResolvedTextContent::Plain(option.text.clone())
}

pub(super) fn ui_value_to_string(value: UiValue) -> Option<String> {
    value
        .text()
        .map(str::to_string)
        .or_else(|| value.number().map(|value| value.to_string()))
        .or_else(|| value.bool().map(|value| value.to_string()))
}

fn resolved_text_snapshot(resolved: &ResolvedTextContent) -> DeclarativeResolvedText {
    match resolved {
        ResolvedTextContent::Plain(value) => DeclarativeResolvedText {
            plain: value.clone(),
            ..Default::default()
        },
        ResolvedTextContent::Localized(key) => DeclarativeResolvedText {
            localized_text: Some(*key),
            ..Default::default()
        },
        ResolvedTextContent::LocalizedFormat(format) => DeclarativeResolvedText {
            localized_text: Some(format.key),
            localized_args: format
                .args
                .iter()
                .map(|arg| (arg.name.to_string(), arg.value.clone()))
                .collect(),
            ..Default::default()
        },
    }
}

fn next_select_value(select: &Select, options: &[DeclarativeResolvedSelectOption]) -> String {
    if options.iter().any(|option| option.value == select.value) {
        return select.value.clone();
    }
    if let Some(option) = options.iter().find(|option| option.selected) {
        return option.value.clone();
    }
    options
        .first()
        .map(|option| option.value.clone())
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
struct RebuiltSelectOption {
    resolved: ResolvedTextContent,
    text: String,
    localized_text: Option<bevy_localization::TextKey>,
    localized_text_format: Option<LocalizedTextFormat>,
    snapshot: DeclarativeResolvedSelectOption,
    runtime_option: beuvy_runtime::AddSelectOption,
}

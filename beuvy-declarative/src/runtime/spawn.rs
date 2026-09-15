use super::bindings::{
    apply_common_bindings_to_entity, condition_expr_matches, conditional_chain_matches,
    resolve_declarative_button_event_bindings,
};
use super::context::DeclarativeUiBuildContext;
use super::controls::{
    build_declarative_button, build_declarative_date_picker, build_declarative_input,
    build_declarative_select, build_declarative_time_picker,
};
use super::state::{
    DeclarativeClassBindings, DeclarativeConditionalChainState, DeclarativeConditionalSubtree,
    DeclarativeContainerSemantic, DeclarativeExplicitDisabled, DeclarativeFieldsetState,
    DeclarativeImageAltBinding, DeclarativeImageSrcBinding, DeclarativeLinkHrefBinding,
    DeclarativeLocalState, DeclarativeNodeId, DeclarativeOnClickAssignment,
    DeclarativeRootComputedLocals, DeclarativeRootViewModel, DeclarativeSelectTextBindings,
    DeclarativeUiSlot,
};
use super::style::{DeclarativeEntityInsert, apply_node_style, insert_runtime_visuals};
use super::text::{build_add_text, content_has_dynamic_bindings, content_needs_select_tracking};
use crate::ast::*;
use crate::style::text_primary_color;
use crate::value::UiValue;
use beuvy_runtime::button::DisabledButton;
use beuvy_runtime::{AddImage, AddLink};
use bevy::ecs::relationship::RelatedSpawner;
use bevy::prelude::*;
use std::collections::HashMap;

pub fn spawn_declarative_ui_tree_collect_slots(
    parent: &mut ChildSpawnerCommands,
    asset: &DeclarativeUiAsset,
    context: DeclarativeUiBuildContext,
) -> (Entity, HashMap<String, Entity>) {
    let mut slots = Vec::new();
    let context = context.with_merged_local_state(
        asset
            .root_state
            .iter()
            .map(|assignment| {
                (
                    assignment.name.clone(),
                    UiValue::from_literal(&assignment.value),
                )
            })
            .collect::<Vec<_>>(),
    );
    let root = spawn_declarative_ui_tree_inner(
        parent,
        asset,
        &asset.root,
        context,
        Some(&mut slots),
        true,
        true,
    );
    (root, slots.into_iter().collect())
}

pub fn spawn_declarative_ui_tree_collect_slots_in_world(
    parent: &mut RelatedSpawner<ChildOf>,
    asset: &DeclarativeUiAsset,
    context: DeclarativeUiBuildContext,
) -> (Entity, HashMap<String, Entity>) {
    let mut slots = Vec::new();
    let context = context.with_merged_local_state(
        asset
            .root_state
            .iter()
            .map(|assignment| {
                (
                    assignment.name.clone(),
                    UiValue::from_literal(&assignment.value),
                )
            })
            .collect::<Vec<_>>(),
    );
    let root = spawn_declarative_ui_tree_inner_in_world(
        parent,
        asset,
        &asset.root,
        context,
        Some(&mut slots),
        true,
        true,
    );
    (root, slots.into_iter().collect())
}

fn spawn_declarative_ui_tree_inner(
    parent: &mut ChildSpawnerCommands,
    asset: &DeclarativeUiAsset,
    node: &DeclarativeUiNode,
    context: DeclarativeUiBuildContext,
    mut slots: Option<&mut Vec<(String, Entity)>>,
    is_root: bool,
    supports_runtime_conditional_subtree_rebuild: bool,
) -> Entity {
    if !node_matches_condition(node, &context) {
        return parent.spawn_empty().id();
    }

    let mut entity = parent.spawn_empty();
    build_spawned_node(
        &mut entity,
        asset,
        node,
        &context,
        is_root,
        supports_runtime_conditional_subtree_rebuild,
    );
    let id = entity.id();
    if let Some(outlet) = outlet_name(node)
        && let Some(slots) = slots.as_deref_mut()
    {
        slots.push((outlet.to_string(), id));
    }
    if let Some(children) = node_children(node) {
        parent.commands().entity(id).with_children(|child_parent| {
            if let Some(marker) = list_marker_text(node, &context) {
                let mut marker_entity = child_parent.spawn_empty();
                marker_entity.insert((
                    build_list_marker_text(&marker),
                    apply_node_style(Node::default(), &list_marker_node_style()),
                ));
            }
            spawn_declarative_child_nodes(
                child_parent,
                asset,
                children,
                context.clone(),
                slots.as_deref_mut(),
                false,
                supports_runtime_conditional_subtree_rebuild,
            );
        });
    }
    id
}

fn spawn_declarative_ui_tree_inner_in_world(
    parent: &mut RelatedSpawner<ChildOf>,
    asset: &DeclarativeUiAsset,
    node: &DeclarativeUiNode,
    context: DeclarativeUiBuildContext,
    mut slots: Option<&mut Vec<(String, Entity)>>,
    is_root: bool,
    supports_runtime_conditional_subtree_rebuild: bool,
) -> Entity {
    if !node_matches_condition(node, &context) {
        return parent.spawn_empty().id();
    }

    let mut entity = parent.spawn_empty();
    build_spawned_node(
        &mut entity,
        asset,
        node,
        &context,
        is_root,
        supports_runtime_conditional_subtree_rebuild,
    );
    let id = entity.id();
    if let Some(outlet) = outlet_name(node)
        && let Some(slots) = slots.as_deref_mut()
    {
        slots.push((outlet.to_string(), id));
    }
    if let Some(children) = node_children(node) {
        entity.with_related_entities::<ChildOf>(|child_parent| {
            if let Some(marker) = list_marker_text(node, &context) {
                let mut marker_entity = child_parent.spawn_empty();
                marker_entity.insert((
                    build_list_marker_text(&marker),
                    apply_node_style(Node::default(), &list_marker_node_style()),
                ));
            }
            spawn_declarative_child_nodes_in_world(
                child_parent,
                asset,
                children,
                context.clone(),
                slots.as_deref_mut(),
                false,
                supports_runtime_conditional_subtree_rebuild,
            );
        });
    }
    id
}

fn spawn_declarative_child_nodes(
    parent: &mut ChildSpawnerCommands,
    asset: &DeclarativeUiAsset,
    children: &[DeclarativeUiNode],
    context: DeclarativeUiBuildContext,
    mut slots: Option<&mut Vec<(String, Entity)>>,
    is_root: bool,
    supports_runtime_conditional_subtree_rebuild: bool,
) {
    let mut previous_branch_matched = None;
    for child in children {
        match child {
            DeclarativeUiNode::Template {
                for_each, children, ..
            } => {
                previous_branch_matched = None;
                for (index, item) in context
                    .template_items(&for_each.source)
                    .iter()
                    .cloned()
                    .enumerate()
                {
                    spawn_declarative_child_nodes(
                        parent,
                        asset,
                        children,
                        context.with_template_iteration(
                            item,
                            &for_each.item_alias,
                            for_each.index_alias.as_deref(),
                            index,
                        ),
                        slots.as_deref_mut(),
                        false,
                        false,
                    );
                }
            }
            _ => {
                if !child_matches_conditional_chain(child, &context, &mut previous_branch_matched) {
                    continue;
                }
                spawn_declarative_ui_tree_inner(
                    parent,
                    asset,
                    child,
                    context.clone(),
                    slots.as_deref_mut(),
                    is_root,
                    supports_runtime_conditional_subtree_rebuild,
                );
            }
        }
    }
}

pub(crate) fn spawn_declarative_child_nodes_in_world(
    parent: &mut RelatedSpawner<ChildOf>,
    asset: &DeclarativeUiAsset,
    children: &[DeclarativeUiNode],
    context: DeclarativeUiBuildContext,
    mut slots: Option<&mut Vec<(String, Entity)>>,
    is_root: bool,
    supports_runtime_conditional_subtree_rebuild: bool,
) {
    let mut previous_branch_matched = None;
    for child in children {
        match child {
            DeclarativeUiNode::Template {
                for_each, children, ..
            } => {
                previous_branch_matched = None;
                for (index, item) in context
                    .template_items(&for_each.source)
                    .iter()
                    .cloned()
                    .enumerate()
                {
                    spawn_declarative_child_nodes_in_world(
                        parent,
                        asset,
                        children,
                        context.with_template_iteration(
                            item,
                            &for_each.item_alias,
                            for_each.index_alias.as_deref(),
                            index,
                        ),
                        slots.as_deref_mut(),
                        false,
                        false,
                    );
                }
            }
            _ => {
                if !child_matches_conditional_chain(child, &context, &mut previous_branch_matched) {
                    continue;
                }
                spawn_declarative_ui_tree_inner_in_world(
                    parent,
                    asset,
                    child,
                    context.clone(),
                    slots.as_deref_mut(),
                    is_root,
                    supports_runtime_conditional_subtree_rebuild,
                );
            }
        }
    }
}

fn build_spawned_node(
    entity: &mut impl DeclarativeEntityInsert,
    asset: &DeclarativeUiAsset,
    node: &DeclarativeUiNode,
    context: &DeclarativeUiBuildContext,
    is_root: bool,
    supports_runtime_conditional_subtree_rebuild: bool,
) {
    insert_context_state(entity, asset, context, is_root);
    entity.insert_component(DeclarativeNodeId(node.node_id().to_string()));
    match node {
        DeclarativeUiNode::Container {
            node_id,
            kind,
            class,
            class_bindings,
            node,
            style_binding,
            outlet,
            show_expr,
            disabled,
            disabled_expr,
            label_for,
            visual_style,
            state_visual_styles,
            ref_binding,
            event_bindings,
            children,
            ..
        } => {
            let mut style_node = merge_node_styles(default_container_node_style(*kind), node);
            if is_root {
                style_node = with_root_scroll_defaults(style_node);
            }
            let mut node_component = apply_node_style(Node::default(), &style_node);
            if is_root && style_node.overflow_y == Some(DeclarativeOverflowAxis::Scroll) {
                node_component.scrollbar_width = crate::style::scrollbar_width();
            }
            entity.insert_component((node_component, Visibility::Inherited));
            entity.insert_component(DeclarativeContainerSemantic {
                kind: *kind,
                label_for: label_for.clone(),
            });
            entity.insert_component(DeclarativeExplicitDisabled(*disabled));
            if matches!(kind, DeclarativeContainerKind::Fieldset) {
                entity.insert_component(DeclarativeFieldsetState {
                    explicit_disabled: *disabled,
                    disabled_expr: disabled_expr.clone(),
                    expr_disabled: false,
                    resolved_disabled: *disabled,
                });
            }
            if outlet.is_some() {
                entity.insert_component(DeclarativeUiSlot);
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                None,
                None,
                None,
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                event_bindings,
                context,
            );
            insert_runtime_visuals(entity, visual_style, state_visual_styles);
            insert_class_bindings(entity, class, class_bindings);
            insert_conditional_subtree_component(
                entity,
                node_id,
                children,
                context,
                supports_runtime_conditional_subtree_rebuild,
            );
        }
        DeclarativeUiNode::Text {
            kind,
            class,
            class_bindings,
            content,
            show_expr,
            ref_binding,
            style,
            ..
        } => {
            let style = merged_text_style(kind, style.clone());
            let (add_text, binding) = build_add_text(content, &style, context);
            entity.insert_component(add_text);
            insert_runtime_visuals(entity, &style.visual_style, &style.state_visual_styles);
            if let Some(binding) = binding {
                entity.insert_component(binding);
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                None,
                None,
                None,
                None,
                ref_binding.as_ref(),
                None,
                &[],
                context,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Image {
            class,
            class_bindings,
            conditional: _,
            show_expr,
            ref_binding,
            style_binding,
            src,
            src_binding,
            alt,
            alt_binding,
            node_override,
            visual_style,
            state_visual_styles,
            ..
        } => {
            entity.insert_component((
                AddImage {
                    src: src.clone(),
                    alt: alt.clone(),
                    class: (!class.is_empty()).then_some(class.clone()),
                },
                apply_node_style(
                    Node::default(),
                    &merge_optional_node_styles(default_image_node_style(), node_override),
                ),
            ));
            if let Some(path) = src_binding {
                entity.insert_component(DeclarativeImageSrcBinding(path.clone()));
            }
            if let Some(path) = alt_binding {
                entity.insert_component(DeclarativeImageAltBinding(path.clone()));
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                None,
                None,
                None,
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                &[],
                context,
            );
            insert_runtime_visuals(entity, visual_style, state_visual_styles);
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Link {
            class,
            class_bindings,
            conditional: _,
            show_expr,
            ref_binding,
            style_binding,
            event_bindings,
            href,
            href_binding,
            content,
            text_style,
            visual_style,
            state_visual_styles,
            ..
        } => {
            let style = merged_text_style(&DeclarativeTextKind::Generic, text_style.clone());
            let (text, _, _) = super::text::button_text_content(content, context);
            entity.insert_component(AddLink {
                name: text.clone(),
                href: href.clone(),
                text,
                class: (!class.is_empty()).then_some(class.clone()),
                label_class: (!class.is_empty()).then_some(class.clone()),
                label_typography: super::text::typography_from_declarative_style(&style),
                visible: show_expr
                    .as_ref()
                    .map(|expr| super::bindings::condition_expr_matches(expr, context))
                    .unwrap_or(true),
                disabled: false,
            });
            if content_has_dynamic_bindings(content) {
                entity.insert_component(super::state::DeclarativeTextBinding(content.clone()));
            }
            if let Some(path) = href_binding {
                entity.insert_component(DeclarativeLinkHrefBinding(path.clone()));
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                None,
                None,
                None,
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                event_bindings,
                context,
            );
            insert_runtime_visuals(entity, visual_style, state_visual_styles);
            insert_runtime_visuals(entity, &style.visual_style, &style.state_visual_styles);
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Hr {
            class,
            class_bindings,
            conditional: _,
            show_expr,
            ref_binding,
            style_binding,
            node_override,
            visual_style,
            state_visual_styles,
            ..
        } => {
            entity.insert_component((
                apply_node_style(
                    Node::default(),
                    &merge_optional_node_styles(default_hr_node_style(), node_override),
                ),
                Visibility::Inherited,
            ));
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                None,
                None,
                None,
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                &[],
                context,
            );
            insert_runtime_visuals(
                entity,
                &merged_visual_style(default_hr_visual_style(), visual_style),
                state_visual_styles,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Button {
            content,
            onclick,
            ref_binding,
            class,
            class_bindings,
            style_binding,
            show_expr,
            disabled,
            ..
        } => {
            entity.insert_component(build_declarative_button(node, context));
            entity.insert_component(DeclarativeExplicitDisabled(*disabled));
            if content_has_dynamic_bindings(content) {
                entity.insert_component(super::state::DeclarativeTextBinding(content.clone()));
            }
            if let Some(bindings) = resolve_declarative_button_event_bindings(node, context) {
                entity.insert_component(super::state::DeclarativeEventBindings(bindings));
            }
            if let Some(DeclarativeOnClick::Assign { name, value }) = onclick {
                entity.insert_component(DeclarativeOnClickAssignment {
                    name: name.clone(),
                    value: value.clone(),
                });
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                None,
                None,
                None,
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                &[],
                context,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Input {
            show_expr,
            disabled_expr,
            disabled,
            value_binding,
            model_binding,
            checked_binding,
            ref_binding,
            event_bindings,
            class,
            class_bindings,
            style_binding,
            ..
        } => {
            entity.insert_component(build_declarative_input(node, context));
            entity.insert_component(DeclarativeExplicitDisabled(*disabled));
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                disabled_expr.as_ref(),
                value_binding.as_deref(),
                model_binding.as_deref(),
                checked_binding.as_deref(),
                ref_binding.as_ref(),
                style_binding.as_ref(),
                event_bindings,
                context,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Select {
            options,
            show_expr,
            disabled_expr,
            disabled,
            value_binding,
            model_binding,
            ref_binding,
            event_bindings,
            class,
            class_bindings,
            style_binding,
            ..
        } => {
            entity.insert_component(build_declarative_select(node, context));
            entity.insert_component(DeclarativeExplicitDisabled(*disabled));
            if options
                .iter()
                .any(|option| content_needs_select_tracking(&option.content))
            {
                entity.insert_component(DeclarativeSelectTextBindings(options.clone()));
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                disabled_expr.as_ref(),
                value_binding.as_deref(),
                model_binding.as_deref(),
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                event_bindings,
                context,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::DatePicker {
            show_expr,
            disabled_expr,
            disabled,
            value_binding,
            model_binding,
            ref_binding,
            event_bindings,
            class,
            class_bindings,
            style_binding,
            ..
        } => {
            entity.insert_component(build_declarative_date_picker(node, context));
            entity.insert_component(DeclarativeExplicitDisabled(*disabled));
            if picker_initial_disabled(*disabled, disabled_expr.as_ref(), context) {
                entity.insert_component(DisabledButton);
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                disabled_expr.as_ref(),
                value_binding.as_deref(),
                model_binding.as_deref(),
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                event_bindings,
                context,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::TimePicker {
            show_expr,
            disabled_expr,
            disabled,
            value_binding,
            model_binding,
            ref_binding,
            event_bindings,
            class,
            class_bindings,
            style_binding,
            ..
        } => {
            entity.insert_component(build_declarative_time_picker(node, context));
            entity.insert_component(DeclarativeExplicitDisabled(*disabled));
            if picker_initial_disabled(*disabled, disabled_expr.as_ref(), context) {
                entity.insert_component(DisabledButton);
            }
            apply_common_bindings_to_entity(
                entity,
                show_expr.as_ref(),
                disabled_expr.as_ref(),
                value_binding.as_deref(),
                model_binding.as_deref(),
                None,
                ref_binding.as_ref(),
                style_binding.as_ref(),
                event_bindings,
                context,
            );
            insert_class_bindings(entity, class, class_bindings);
        }
        DeclarativeUiNode::Template { .. } => {
            panic!("template nodes are expanded by the parent declarative builder")
        }
    }
}

fn picker_initial_disabled(
    disabled: bool,
    disabled_expr: Option<&DeclarativeConditionExpr>,
    context: &DeclarativeUiBuildContext,
) -> bool {
    // Bake the build-time disabled state onto the picker root (mirrors how
    // `build_declarative_button` resolves `disabled` into `AddButton`): the
    // picker trigger does not exist yet, so the runtime sync propagates this
    // marker to the trigger afterwards and keeps both reconciled.
    disabled
        || disabled_expr
            .as_ref()
            .map(|expr| condition_expr_matches(expr, context))
            .unwrap_or(false)
}

pub fn rematerialize_declarative_container_children_in_world(
    entity: &mut EntityWorldMut,
    asset: &DeclarativeUiAsset,
    node: &DeclarativeUiNode,
    context: DeclarativeUiBuildContext,
) {
    let DeclarativeUiNode::Container {
        node_id, children, ..
    } = node
    else {
        panic!("runtime subtree rematerialization requires a container node");
    };

    entity.despawn_related::<Children>();
    entity.with_related_entities::<ChildOf>(|parent| {
        spawn_declarative_child_nodes_in_world(
            parent,
            asset,
            children,
            context.clone(),
            None,
            false,
            true,
        );
    });
    sync_conditional_subtree_component(entity, node_id, children, &context, true);
}

fn insert_class_bindings(
    entity: &mut impl DeclarativeEntityInsert,
    base_class: &str,
    bindings: &[DeclarativeClassBinding],
) {
    if bindings.is_empty() && base_class.trim().is_empty() {
        return;
    }
    entity.insert_component(DeclarativeClassBindings {
        base_class: base_class.to_string(),
        bindings: bindings.to_vec(),
        resolved_class: String::new(),
    });
}

fn insert_context_state(
    entity: &mut impl DeclarativeEntityInsert,
    asset: &DeclarativeUiAsset,
    context: &DeclarativeUiBuildContext,
    is_root: bool,
) {
    if is_root && !asset.root_state.is_empty() {
        entity.insert_component(DeclarativeLocalState(
            asset
                .root_state
                .iter()
                .map(|assignment| {
                    (
                        assignment.name.clone(),
                        UiValue::from_literal(&assignment.value),
                    )
                })
                .collect(),
        ));
    }
    if !asset.root_computed.is_empty() {
        entity.insert_component(DeclarativeRootComputedLocals::from(
            asset.root_computed.as_slice(),
        ));
    }
    entity.insert_component(DeclarativeRootViewModel(context.root().clone()));
    if is_root {
    } else {
        let root_state_names = asset
            .root_state
            .iter()
            .map(|assignment| assignment.name.as_str())
            .collect::<std::collections::HashSet<_>>();
        let local_state = context
            .local_state()
            .iter()
            .filter(|(name, _)| !root_state_names.contains(name.as_str()))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect::<std::collections::HashMap<_, _>>();
        if !local_state.is_empty() {
            entity.insert_component(DeclarativeLocalState(local_state));
        }
    }
}

fn insert_conditional_subtree_component(
    entity: &mut impl DeclarativeEntityInsert,
    container_node_id: &str,
    children: &[DeclarativeUiNode],
    context: &DeclarativeUiBuildContext,
    supports_runtime_conditional_subtree_rebuild: bool,
) {
    let Some(component) = conditional_subtree_component(
        container_node_id,
        children,
        context,
        supports_runtime_conditional_subtree_rebuild,
    ) else {
        return;
    };
    entity.insert_component(component);
}

pub(crate) fn sync_conditional_subtree_component(
    entity: &mut EntityWorldMut,
    container_node_id: &str,
    children: &[DeclarativeUiNode],
    context: &DeclarativeUiBuildContext,
    supports_runtime_conditional_subtree_rebuild: bool,
) {
    let component = conditional_subtree_component(
        container_node_id,
        children,
        context,
        supports_runtime_conditional_subtree_rebuild,
    );
    if let Some(component) = component {
        entity.insert(component);
    } else {
        entity.remove::<DeclarativeConditionalSubtree>();
    }
}

fn conditional_subtree_component(
    container_node_id: &str,
    children: &[DeclarativeUiNode],
    context: &DeclarativeUiBuildContext,
    supports_runtime_conditional_subtree_rebuild: bool,
) -> Option<DeclarativeConditionalSubtree> {
    if !supports_runtime_conditional_subtree_rebuild {
        return None;
    }

    let chains = direct_conditional_chain_states(children, context);
    if chains.is_empty() {
        return None;
    }

    Some(DeclarativeConditionalSubtree {
        container_node_id: container_node_id.to_string(),
        chains,
    })
}

pub fn direct_conditional_chain_states(
    children: &[DeclarativeUiNode],
    context: &DeclarativeUiBuildContext,
) -> Vec<DeclarativeConditionalChainState> {
    let mut chains = Vec::new();
    let mut index = 0;
    while index < children.len() {
        match node_conditional(&children[index]) {
            Some(DeclarativeConditional::Always) | None => {
                index += 1;
            }
            Some(DeclarativeConditional::If(_)) => {
                let start_index = index;
                let mut end_index = index;
                while end_index + 1 < children.len() {
                    match node_conditional(&children[end_index + 1]) {
                        Some(DeclarativeConditional::ElseIf(_))
                        | Some(DeclarativeConditional::Else) => {
                            end_index += 1;
                        }
                        Some(DeclarativeConditional::Always)
                        | Some(DeclarativeConditional::If(_))
                        | None => break,
                    }
                }

                let mut previous_branch_matched = None;
                let mut active_branch_index = None;
                for (branch_offset, child) in children[start_index..=end_index].iter().enumerate() {
                    if child_matches_conditional_chain(child, context, &mut previous_branch_matched)
                    {
                        active_branch_index = Some(branch_offset);
                        break;
                    }
                }

                chains.push(DeclarativeConditionalChainState {
                    start_index,
                    end_index,
                    active_branch_index,
                });
                index = end_index + 1;
            }
            Some(DeclarativeConditional::ElseIf(_)) | Some(DeclarativeConditional::Else) => {
                index += 1;
            }
        }
    }

    chains
}

fn node_matches_condition(node: &DeclarativeUiNode, context: &DeclarativeUiBuildContext) -> bool {
    match node {
        DeclarativeUiNode::Container { conditional, .. }
        | DeclarativeUiNode::Text { conditional, .. }
        | DeclarativeUiNode::Image { conditional, .. }
        | DeclarativeUiNode::Link { conditional, .. }
        | DeclarativeUiNode::Hr { conditional, .. }
        | DeclarativeUiNode::Button { conditional, .. }
        | DeclarativeUiNode::Input { conditional, .. }
        | DeclarativeUiNode::Select { conditional, .. }
        | DeclarativeUiNode::DatePicker { conditional, .. }
        | DeclarativeUiNode::TimePicker { conditional, .. } => {
            super::bindings::conditional_matches(conditional, context)
        }
        DeclarativeUiNode::Template { .. } => true,
    }
}

fn child_matches_conditional_chain(
    node: &DeclarativeUiNode,
    context: &DeclarativeUiBuildContext,
    previous_branch_matched: &mut Option<bool>,
) -> bool {
    match node {
        DeclarativeUiNode::Container { conditional, .. }
        | DeclarativeUiNode::Text { conditional, .. }
        | DeclarativeUiNode::Image { conditional, .. }
        | DeclarativeUiNode::Link { conditional, .. }
        | DeclarativeUiNode::Hr { conditional, .. }
        | DeclarativeUiNode::Button { conditional, .. }
        | DeclarativeUiNode::Input { conditional, .. }
        | DeclarativeUiNode::Select { conditional, .. }
        | DeclarativeUiNode::DatePicker { conditional, .. }
        | DeclarativeUiNode::TimePicker { conditional, .. } => {
            conditional_chain_matches(conditional, context, previous_branch_matched)
        }
        DeclarativeUiNode::Template { .. } => {
            *previous_branch_matched = None;
            true
        }
    }
}

pub(crate) fn node_conditional(node: &DeclarativeUiNode) -> Option<&DeclarativeConditional> {
    match node {
        DeclarativeUiNode::Container { conditional, .. }
        | DeclarativeUiNode::Text { conditional, .. }
        | DeclarativeUiNode::Image { conditional, .. }
        | DeclarativeUiNode::Link { conditional, .. }
        | DeclarativeUiNode::Hr { conditional, .. }
        | DeclarativeUiNode::Button { conditional, .. }
        | DeclarativeUiNode::Input { conditional, .. }
        | DeclarativeUiNode::Select { conditional, .. }
        | DeclarativeUiNode::DatePicker { conditional, .. }
        | DeclarativeUiNode::TimePicker { conditional, .. } => Some(conditional),
        DeclarativeUiNode::Template { .. } => None,
    }
}

fn outlet_name(node: &DeclarativeUiNode) -> Option<&str> {
    match node {
        DeclarativeUiNode::Container { outlet, .. } => outlet.as_deref(),
        _ => None,
    }
}

fn node_children(node: &DeclarativeUiNode) -> Option<&[DeclarativeUiNode]> {
    match node {
        DeclarativeUiNode::Container { children, .. } => Some(children),
        _ => None,
    }
}

pub(crate) fn default_container_node_style(kind: DeclarativeContainerKind) -> DeclarativeNodeStyle {
    let mut style = DeclarativeNodeStyle::default();
    match kind {
        DeclarativeContainerKind::Fieldset => {
            style.flex_direction = Some(DeclarativeFlexDirection::Column);
            style.row_gap = Some(DeclarativeVal::Px(10.0));
            style.padding = Some(uniform_rect(12.0));
            style.border = Some(uniform_rect(1.0));
            style.margin = Some(axis_rect(0.0, 10.0));
        }
        DeclarativeContainerKind::UnorderedList | DeclarativeContainerKind::OrderedList => {
            style.flex_direction = Some(DeclarativeFlexDirection::Column);
            style.row_gap = Some(DeclarativeVal::Px(6.0));
            style.margin = Some(axis_rect(0.0, 10.0));
        }
        DeclarativeContainerKind::ListItem => {
            style.flex_direction = Some(DeclarativeFlexDirection::Row);
            style.column_gap = Some(DeclarativeVal::Px(8.0));
            style.align_items = Some(DeclarativeAlignItems::FlexStart);
        }
        DeclarativeContainerKind::Form => {
            style.flex_direction = Some(DeclarativeFlexDirection::Column);
            style.row_gap = Some(DeclarativeVal::Px(12.0));
        }
        DeclarativeContainerKind::Table
        | DeclarativeContainerKind::TableHead
        | DeclarativeContainerKind::TableBody
        | DeclarativeContainerKind::TableFoot => {
            style.flex_direction = Some(DeclarativeFlexDirection::Column);
        }
        DeclarativeContainerKind::TableCaption => {
            // caption renders as a regular container inside table; keep generic flow
        }
        DeclarativeContainerKind::TableRow => {
            style.flex_direction = Some(DeclarativeFlexDirection::Row);
        }
        DeclarativeContainerKind::TableHeaderCell | DeclarativeContainerKind::TableCell => {
            style.flex_grow = Some(1.0);
            style.flex_shrink = Some(1.0);
            style.flex_basis = Some(DeclarativeVal::Px(0.0));
            style.min_width = Some(DeclarativeVal::Px(0.0));
        }
        _ => {}
    }
    style
}

pub(crate) fn with_root_scroll_defaults(mut style: DeclarativeNodeStyle) -> DeclarativeNodeStyle {
    // Declarative root should scroll vertically by default without stealing explicit user choice.
    // Only fill missing fields so overflow-hidden/visible/clip/scroll on the root are respected.
    if style.overflow_y.is_none() {
        style.overflow_y = Some(DeclarativeOverflowAxis::Scroll);
    }
    if style.min_width.is_none() {
        style.min_width = Some(DeclarativeVal::Px(0.0));
    }
    if style.min_height.is_none() {
        style.min_height = Some(DeclarativeVal::Px(0.0));
    }
    style
}

fn default_image_node_style() -> DeclarativeNodeStyle {
    DeclarativeNodeStyle {
        display: Some(DeclarativeDisplay::Block),
        ..Default::default()
    }
}

fn default_hr_node_style() -> DeclarativeNodeStyle {
    DeclarativeNodeStyle {
        width: Some(DeclarativeVal::Percent(100.0)),
        height: Some(DeclarativeVal::Px(1.0)),
        margin: Some(axis_rect(0.0, 12.0)),
        ..Default::default()
    }
}

fn default_hr_visual_style() -> DeclarativeVisualStyle {
    DeclarativeVisualStyle {
        background_color: Some("#d8dee9".to_string()),
        ..Default::default()
    }
}

fn merged_text_style(
    kind: &DeclarativeTextKind,
    mut style: DeclarativeTextStyle,
) -> DeclarativeTextStyle {
    match kind {
        DeclarativeTextKind::Generic | DeclarativeTextKind::Paragraph => {}
        DeclarativeTextKind::Legend => {
            style.size = style.size.max(16.0);
            if style.color.is_none() {
                style.color = Some("#334155".to_string());
            }
        }
        DeclarativeTextKind::Small => {
            style.size = style.size.min(12.0);
            if style.color.is_none() {
                style.color = Some("#64748b".to_string());
            }
        }
        DeclarativeTextKind::Strong => {
            style.weight.get_or_insert(600);
            if style.color.is_none() {
                style.color = Some("#0f172a".to_string());
            }
        }
        DeclarativeTextKind::Emphasis => {
            style
                .font_style
                .get_or_insert(beuvy_runtime::text::TypographyFontStyle::Italic);
            if style.color.is_none() {
                style.color = Some("#1d4ed8".to_string());
            }
        }
        DeclarativeTextKind::Heading { level } => match level {
            1 => style.size = style.size.max(30.0),
            2 => style.size = style.size.max(26.0),
            3 => style.size = style.size.max(22.0),
            4 => style.size = style.size.max(19.0),
            5 => style.size = style.size.max(17.0),
            _ => style.size = style.size.max(15.0),
        },
    }
    style
}

pub(crate) fn merge_node_styles(
    mut base: DeclarativeNodeStyle,
    override_style: &DeclarativeNodeStyle,
) -> DeclarativeNodeStyle {
    macro_rules! apply_field {
        ($field:ident) => {
            if override_style.$field.is_some() {
                base.$field = override_style.$field.clone();
            }
        };
    }

    apply_field!(width);
    apply_field!(height);
    apply_field!(min_width);
    apply_field!(min_height);
    apply_field!(max_width);
    apply_field!(max_height);
    apply_field!(flex_direction);
    apply_field!(justify_content);
    apply_field!(align_items);
    apply_field!(align_content);
    apply_field!(align_self);
    apply_field!(flex_wrap);
    apply_field!(flex_grow);
    apply_field!(flex_shrink);
    apply_field!(flex_basis);
    apply_field!(row_gap);
    apply_field!(column_gap);
    apply_field!(padding);
    apply_field!(margin);
    apply_field!(border);
    apply_field!(border_radius);
    apply_field!(overflow_x);
    apply_field!(overflow_y);
    apply_field!(display);
    apply_field!(position_type);
    apply_field!(left);
    apply_field!(right);
    apply_field!(top);
    apply_field!(bottom);
    apply_field!(grid_auto_flow);
    apply_field!(grid_template_columns);
    apply_field!(grid_template_rows);
    apply_field!(grid_column);
    apply_field!(grid_row);

    // also ensure grid helpers are used for any extra merging (future compatibility)
    crate::runtime::grid::merge_grid_styles(&mut base, override_style);

    base
}

fn merge_optional_node_styles(
    base: DeclarativeNodeStyle,
    override_style: &Option<DeclarativeNodeStyle>,
) -> DeclarativeNodeStyle {
    override_style
        .as_ref()
        .map(|style| merge_node_styles(base.clone(), style))
        .unwrap_or(base)
}

fn merged_visual_style(
    mut base: DeclarativeVisualStyle,
    override_style: &DeclarativeVisualStyle,
) -> DeclarativeVisualStyle {
    if override_style.background_color.is_some() {
        base.background_color = override_style.background_color.clone();
    }
    if override_style.text_color.is_some() {
        base.text_color = override_style.text_color.clone();
    }
    if override_style.border_color.is_some() {
        base.border_color = override_style.border_color.clone();
    }
    if override_style.outline_width.is_some() {
        base.outline_width = override_style.outline_width;
    }
    if override_style.outline_color.is_some() {
        base.outline_color = override_style.outline_color.clone();
    }
    if override_style.opacity.is_some() {
        base.opacity = override_style.opacity;
    }
    if override_style.transition_property.is_some() {
        base.transition_property = override_style.transition_property;
    }
    if override_style.transition_duration_ms.is_some() {
        base.transition_duration_ms = override_style.transition_duration_ms;
    }
    if override_style.transition_timing.is_some() {
        base.transition_timing = override_style.transition_timing;
    }
    base
}

fn uniform_rect(px: f32) -> DeclarativeUiRect {
    DeclarativeUiRect {
        left: Some(DeclarativeVal::Px(px)),
        right: Some(DeclarativeVal::Px(px)),
        top: Some(DeclarativeVal::Px(px)),
        bottom: Some(DeclarativeVal::Px(px)),
    }
}

fn axis_rect(horizontal: f32, vertical: f32) -> DeclarativeUiRect {
    DeclarativeUiRect {
        left: Some(DeclarativeVal::Px(horizontal)),
        right: Some(DeclarativeVal::Px(horizontal)),
        top: Some(DeclarativeVal::Px(vertical)),
        bottom: Some(DeclarativeVal::Px(vertical)),
    }
}

fn list_marker_text(
    node: &DeclarativeUiNode,
    context: &DeclarativeUiBuildContext,
) -> Option<String> {
    let DeclarativeUiNode::Container {
        kind: DeclarativeContainerKind::ListItem,
        ..
    } = node
    else {
        return None;
    };
    let index = context
        .local_state()
        .get("index")
        .and_then(|value| value.number())
        .map(|value| value as usize + 1);
    Some(match index {
        Some(index) => format!("{index}."),
        None => "\u{2022}".to_string(),
    })
}

fn list_marker_node_style() -> DeclarativeNodeStyle {
    DeclarativeNodeStyle {
        margin: Some(DeclarativeUiRect {
            left: None,
            right: Some(DeclarativeVal::Px(4.0)),
            top: None,
            bottom: None,
        }),
        ..Default::default()
    }
}

fn build_list_marker_text(text: &str) -> beuvy_runtime::text::AddText {
    beuvy_runtime::text::AddText {
        text: text.to_string(),
        color: text_primary_color(),
        ..Default::default()
    }
    .typography(beuvy_runtime::text::TypographyStyle {
        font_size: 14.0,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::super::shell::materialize_declarative_ui_shell_on_entity_in_world;
    use super::*;
    use crate::runtime::context::DeclarativeUiBuildContext;
    use crate::runtime::state::DeclarativeConditionalSubtree;
    use crate::{UiValue, parse_declarative_ui_asset};
    #[allow(unused_imports)]
    use bevy::prelude::*;

    #[test]
    fn sibling_conditional_chain_materializes_only_first_matching_branch() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <slot name="graphic" v-if="tab === 'graphic'" />
                <slot name="audio" v-else-if="tab === 'audio'" />
                <slot name="general" v-else />
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();

        let collected_slots = materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(parent),
            &asset,
            DeclarativeUiBuildContext::default()
                .with_local_state([("tab".to_string(), UiValue::from("graphic"))]),
        );

        assert!(collected_slots.contains_key("graphic"));
        assert!(!collected_slots.contains_key("audio"));
        assert!(!collected_slots.contains_key("general"));
    }

    #[test]
    fn sibling_conditional_chain_uses_else_when_no_prior_branch_matches() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <slot name="graphic" v-if="tab === 'graphic'" />
                <slot name="audio" v-else-if="tab === 'audio'" />
                <slot name="general" v-else />
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();

        let collected_slots = materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(parent),
            &asset,
            DeclarativeUiBuildContext::default()
                .with_local_state([("tab".to_string(), UiValue::from("general"))]),
        );

        assert!(!collected_slots.contains_key("graphic"));
        assert!(!collected_slots.contains_key("audio"));
        assert!(collected_slots.contains_key("general"));
    }

    #[test]
    fn root_container_records_conditional_subtree_metadata() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <slot name="graphic" v-if="tab === 'graphic'" />
                <slot name="audio" v-else-if="tab === 'audio'" />
                <slot name="general" v-else />
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();

        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(parent),
            &asset,
            DeclarativeUiBuildContext::default()
                .with_local_state([("tab".to_string(), UiValue::from("audio"))]),
        );

        let subtree = app
            .world()
            .get::<DeclarativeConditionalSubtree>(parent)
            .expect("root container should record conditional subtree metadata");
        assert_eq!(subtree.container_node_id, "0");
        assert_eq!(subtree.chains.len(), 1);
        assert_eq!(subtree.chains[0].start_index, 0);
        assert_eq!(subtree.chains[0].end_index, 2);
        assert_eq!(subtree.chains[0].active_branch_index, Some(1));
    }

    #[test]
    fn template_descendants_do_not_record_conditional_subtree_metadata() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <template v-for="entry in items">
                  <section>
                    <slot name="detail" v-if="entry.visible" />
                    <slot name="fallback" v-else />
                  </section>
                </template>
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();

        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(parent),
            &asset,
            DeclarativeUiBuildContext::default().with_local_state([(
                "items".to_string(),
                UiValue::list([UiValue::object([("visible", UiValue::from(true))])]),
            )]),
        );

        let mut query = app.world_mut().query::<&DeclarativeConditionalSubtree>();
        assert_eq!(query.iter(app.world()).count(), 0);
    }

    #[test]
    fn shell_v_show_false_hides_nested_container_and_text_via_inherited() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div v-show="info_panel.visible">
                <header>{{ info_panel.title }}</header>
                <main>{{ info_panel.text }}</main>
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();

        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default().with_root(UiValue::object([(
                "info_panel",
                UiValue::object([
                    ("visible", UiValue::from(false)),
                    ("title", UiValue::from("Title")),
                    ("text", UiValue::from("Body")),
                ]),
            )])),
        );

        assert_eq!(
            app.world().get::<Visibility>(host),
            Some(&Visibility::Hidden),
            "root with v-show=false should be Hidden"
        );

        // All descendants should be Inherited, never Visible, so they hide with parent.
        let mut query = app.world_mut().query::<(Entity, &Visibility)>();
        let mut descendant_count = 0;
        for (entity, vis) in query.iter(app.world()) {
            if entity == host {
                continue;
            }
            descendant_count += 1;
            assert_eq!(
                *vis,
                Visibility::Inherited,
                "nested descendant {entity:?} should be Inherited, got {vis:?}"
            );
        }
        assert!(
            descendant_count >= 2,
            "expected at least header/main descendants, got {descendant_count}"
        );
    }

    #[test]
    fn shell_v_show_true_is_inherited_and_respects_hidden_parent() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div v-show="visible">
                <div><span>child</span></div>
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");

        // Case 1: visible parent -> root should be Inherited (visible at root)
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default()
                .with_root(UiValue::object([("visible", UiValue::from(true))])),
        );
        assert_eq!(
            app.world().get::<Visibility>(host),
            Some(&Visibility::Inherited),
            "root with v-show=true should be Inherited (visible at root but inheritable)"
        );
        let mut query = app.world_mut().query::<(Entity, &Visibility)>();
        for (entity, vis) in query.iter(app.world()) {
            if entity == host {
                continue;
            }
            assert_eq!(
                *vis,
                Visibility::Inherited,
                "descendant {entity:?} with v-show=true parent should be Inherited"
            );
        }

        // Case 2: hidden parent -> child with v-show=true should still be Inherited, not Visible
        let mut app2 = App::new();
        let hidden_parent = app2
            .world_mut()
            .spawn((Node::default(), Visibility::Hidden))
            .id();
        let host2 = app2.world_mut().spawn(ChildOf(hidden_parent)).id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app2.world_mut().entity_mut(host2),
            &asset,
            DeclarativeUiBuildContext::default()
                .with_root(UiValue::object([("visible", UiValue::from(true))])),
        );
        assert_eq!(
            app2.world().get::<Visibility>(host2),
            Some(&Visibility::Inherited),
            "root with v-show=true under hidden parent must be Inherited, not Visible"
        );
    }

    #[test]
    fn declarative_node_without_v_show_inherits_parent() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <div><span>hello</span></div>
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        // Root without v-show should be Inherited
        assert_eq!(
            app.world().get::<Visibility>(host),
            Some(&Visibility::Inherited)
        );
        let mut query = app.world_mut().query::<(Entity, &Visibility)>();
        for (entity, vis) in query.iter(app.world()) {
            assert_eq!(
                *vis,
                Visibility::Inherited,
                "every declarative node without v-show should be Inherited, entity {entity:?} got {vis:?}"
            );
        }

        // Also verify that under a hidden parent, an Inherited child would hide via propagation
        let mut app2 = App::new();
        let hidden_parent = app2
            .world_mut()
            .spawn((Node::default(), Visibility::Hidden))
            .id();
        let host2 = app2.world_mut().spawn(ChildOf(hidden_parent)).id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app2.world_mut().entity_mut(host2),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        assert_eq!(
            app2.world().get::<Visibility>(host2),
            Some(&Visibility::Inherited)
        );
    }

    #[test]
    fn normal_tree_v_show_false_hides_nested_descendants_via_inherited() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div v-show="visible">
                <div><span>nested</span></div>
              </div>
            </template>
            "#,
        )
        .expect("asset should parse");
        let mut app = App::new();
        // Use startup system to exercise the normal declarative tree spawning path
        let asset_clone = asset.clone();
        app.add_systems(Startup, move |mut commands: Commands| {
            let parent = commands
                .spawn((Node::default(), Visibility::Inherited))
                .id();
            commands.entity(parent).with_children(|parent| {
                crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots(
                    parent,
                    &asset_clone,
                    DeclarativeUiBuildContext::default()
                        .with_root(UiValue::object([("visible", UiValue::from(false))])),
                );
            });
        });
        app.update();

        let mut query = app.world_mut().query::<&Visibility>();
        let vis: Vec<Visibility> = query.iter(app.world()).copied().collect();
        assert!(
            vis.contains(&Visibility::Hidden),
            "normal tree root with v-show=false should be Hidden, got {vis:?}"
        );
        assert!(
            !vis.contains(&Visibility::Visible),
            "no declarative descendant should be Visible; got {vis:?}"
        );
        for v in &vis {
            assert!(
                matches!(v, Visibility::Hidden | Visibility::Inherited),
                "unexpected visibility {v:?}"
            );
        }
    }

    #[test]
    fn table_default_flex_layout_after_materialization() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <table>
                  <thead><tr><th>H1</th><th>H2</th></tr></thead>
                  <tbody><tr><td>A</td><td>B</td></tr></tbody>
                  <tfoot><tr><td>F</td></tr></tfoot>
                </table>
              </div>
            </template>
            "#,
        )
        .expect("table asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );

        let mut query = app
            .world_mut()
            .query::<(&crate::runtime::state::DeclarativeContainerSemantic, &Node)>();
        let mut found_table = false;
        let mut found_head = false;
        let mut found_body = false;
        let mut found_foot = false;
        let mut found_row = false;
        let mut found_cell = false;
        let mut found_header_cell = false;
        for (semantic, node) in query.iter(app.world()) {
            match semantic.kind {
                crate::DeclarativeContainerKind::Table => {
                    found_table = true;
                    assert_eq!(
                        node.flex_direction,
                        FlexDirection::Column,
                        "table should be column"
                    );
                }
                crate::DeclarativeContainerKind::TableHead => {
                    found_head = true;
                    assert_eq!(node.flex_direction, FlexDirection::Column);
                }
                crate::DeclarativeContainerKind::TableBody => {
                    found_body = true;
                    assert_eq!(node.flex_direction, FlexDirection::Column);
                }
                crate::DeclarativeContainerKind::TableFoot => {
                    found_foot = true;
                    assert_eq!(node.flex_direction, FlexDirection::Column);
                }
                crate::DeclarativeContainerKind::TableRow => {
                    found_row = true;
                    assert_eq!(node.flex_direction, FlexDirection::Row);
                }
                crate::DeclarativeContainerKind::TableCell => {
                    found_cell = true;
                    assert_eq!(node.flex_grow, 1.0);
                    assert_eq!(node.flex_shrink, 1.0);
                    assert_eq!(node.flex_basis, Val::Px(0.0));
                    assert_eq!(node.min_width, Val::Px(0.0));
                }
                crate::DeclarativeContainerKind::TableHeaderCell => {
                    found_header_cell = true;
                    assert_eq!(node.flex_grow, 1.0);
                    assert_eq!(node.flex_shrink, 1.0);
                    assert_eq!(node.flex_basis, Val::Px(0.0));
                    assert_eq!(node.min_width, Val::Px(0.0));
                }
                _ => {}
            }
        }
        assert!(found_table, "table semantic should exist");
        assert!(found_head, "thead semantic should exist");
        assert!(found_body, "tbody semantic should exist");
        assert!(found_foot, "tfoot semantic should exist");
        assert!(found_row, "tr semantic should exist");
        assert!(found_cell, "td semantic should exist");
        assert!(found_header_cell, "th semantic should exist");
    }

    #[test]
    fn table_cell_user_class_can_override_flex_defaults() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <tbody>
                  <tr>
                    <td class="flex-none">fixed</td>
                    <td>flex</td>
                  </tr>
                </tbody>
              </table>
            </template>
            "#,
        )
        .expect("table with class override should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );

        let mut query = app
            .world_mut()
            .query::<(&crate::runtime::state::DeclarativeContainerSemantic, &Node)>();
        let mut cells: Vec<(crate::DeclarativeContainerKind, Node)> = Vec::new();
        for (semantic, node) in query.iter(app.world()) {
            if matches!(
                semantic.kind,
                crate::DeclarativeContainerKind::TableCell
                    | crate::DeclarativeContainerKind::TableHeaderCell
            ) {
                cells.push((semantic.kind, node.clone()));
            }
        }
        assert_eq!(cells.len(), 2, "expected two cells, got {cells:?}");
        // One cell should keep defaults (flex_grow 1), the other overridden to 0 via flex-none
        let has_default = cells.iter().any(|(_, node)| node.flex_grow == 1.0);
        let has_overridden = cells.iter().any(|(_, node)| node.flex_grow == 0.0);
        assert!(
            has_default,
            "one cell should keep default flex_grow 1, got {cells:?}"
        );
        assert!(
            has_overridden,
            "one cell should be overridden to flex_grow 0 via flex-none, got {cells:?}"
        );
        // Overridden cell should have flex_basis Auto per flex-none definition
        let overridden_basis = cells
            .iter()
            .find(|(_, node)| node.flex_grow == 0.0)
            .map(|(_, node)| node.flex_basis);
        assert_eq!(overridden_basis, Some(Val::Auto));
    }

    #[test]
    fn table_template_v_for_rows_expand_via_shell_materialization() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <tbody>
                  <template v-for="row in rows">
                    <tr><td>{{ row.name }}</td><td>{{ row.count }}</td></tr>
                  </template>
                </tbody>
              </table>
            </template>
            "#,
        )
        .expect("table v-for asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        let rows = UiValue::list([
            UiValue::object([
                ("name", UiValue::from("alpha")),
                ("count", UiValue::from(1)),
            ]),
            UiValue::object([("name", UiValue::from("beta")), ("count", UiValue::from(2))]),
            UiValue::object([
                ("name", UiValue::from("gamma")),
                ("count", UiValue::from(3)),
            ]),
        ]);
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default().with_local_state([("rows".to_string(), rows)]),
        );

        let mut row_query = app
            .world_mut()
            .query::<&crate::runtime::state::DeclarativeContainerSemantic>();
        let row_count = row_query
            .iter(app.world())
            .filter(|semantic| semantic.kind == crate::DeclarativeContainerKind::TableRow)
            .count();
        assert_eq!(row_count, 3, "template v-for should expand to 3 rows");

        let mut cell_query = app
            .world_mut()
            .query::<&crate::runtime::state::DeclarativeContainerSemantic>();
        let cell_count = cell_query
            .iter(app.world())
            .filter(|semantic| {
                matches!(
                    semantic.kind,
                    crate::DeclarativeContainerKind::TableCell
                        | crate::DeclarativeContainerKind::TableHeaderCell
                )
            })
            .count();
        assert_eq!(cell_count, 6, "each row has 2 cells, 3 rows => 6 cells");
    }

    #[test]
    fn table_template_v_for_with_props_items_expands_via_shell_materialization() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <tbody>
                  <template v-for="item in props.items">
                    <tr><td>{{ item.name }}</td><td>{{ item.count }}</td></tr>
                  </template>
                </tbody>
                <tfoot><tr><td>Total</td><td>{{ props.items.length }}</td></tr></tfoot>
              </table>
            </template>
            "#,
        )
        .expect("table v-for with props asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        let items = UiValue::list([
            UiValue::object([
                ("name", UiValue::from("Engine")),
                ("count", UiValue::from(3)),
            ]),
            UiValue::object([
                ("name", UiValue::from("Shield")),
                ("count", UiValue::from(8)),
            ]),
            UiValue::object([
                ("name", UiValue::from("Fuel")),
                ("count", UiValue::from(42)),
            ]),
        ]);
        let root = UiValue::object([
            ("title", UiValue::from("Beuvy declarative example")),
            ("items", items),
        ]);
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default().with_root(root),
        );

        let mut row_query = app
            .world_mut()
            .query::<&crate::runtime::state::DeclarativeContainerSemantic>();
        let row_count = row_query
            .iter(app.world())
            .filter(|semantic| semantic.kind == crate::DeclarativeContainerKind::TableRow)
            .count();
        assert_eq!(
            row_count, 4,
            "props.items v-for should expand to 3 body rows + 1 footer row"
        );

        // filter to body rows only via parent tbody? easier: total cells expectation
        let mut cell_query = app
            .world_mut()
            .query::<&crate::runtime::state::DeclarativeContainerSemantic>();
        let cell_count = cell_query
            .iter(app.world())
            .filter(|semantic| {
                matches!(
                    semantic.kind,
                    crate::DeclarativeContainerKind::TableCell
                        | crate::DeclarativeContainerKind::TableHeaderCell
                )
            })
            .count();
        // 3 body rows *2 + 1 footer row *2 = 8
        assert_eq!(cell_count, 8, "3 body rows + 1 footer row => 8 cells");

        // verify footer total text is "3" (props.items.length) via context string eval
        let check_ctx = DeclarativeUiBuildContext::default().with_root(UiValue::object([(
            "items",
            UiValue::list([
                UiValue::object([("name", UiValue::from("a"))]),
                UiValue::object([("name", UiValue::from("b"))]),
                UiValue::object([("name", UiValue::from("c"))]),
            ]),
        )]));
        assert_eq!(
            check_ctx.string("props.items.length"),
            Some("3".to_string())
        );
        // Also verify title resolves via props
        let title_ctx = DeclarativeUiBuildContext::default().with_root(UiValue::object([(
            "title",
            UiValue::from("Beuvy declarative example"),
        )]));
        assert_eq!(
            title_ctx.string("props.title"),
            Some("Beuvy declarative example".to_string())
        );
    }

    #[test]
    fn caption_materializes_with_children() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <caption>Caption text</caption>
                <tbody><tr><td>A</td></tr></tbody>
              </table>
            </template>
            "#,
        )
        .expect("caption asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let mut query = app
            .world_mut()
            .query::<&crate::runtime::state::DeclarativeContainerSemantic>();
        let caption_count = query
            .iter(app.world())
            .filter(|s| s.kind == crate::DeclarativeContainerKind::TableCaption)
            .count();
        assert_eq!(caption_count, 1, "caption should materialize");
        // also ensure at least one AddText child exists (caption text)
        let text_count = app
            .world_mut()
            .query::<&beuvy_runtime::text::AddText>()
            .iter(app.world())
            .count();
        assert!(
            text_count >= 1,
            "caption text should materialize, found {text_count}"
        );
    }

    #[test]
    fn colspan_materializes_flex_and_grid_placement() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <tbody>
                  <tr><td colspan="3">spanned</td><td>other</td></tr>
                </tbody>
              </table>
            </template>
            "#,
        )
        .expect("colspan materialization should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let mut query = app
            .world_mut()
            .query::<(&crate::runtime::state::DeclarativeContainerSemantic, &Node)>();
        let mut spanned_found = false;
        let mut other_found = false;
        for (semantic, node) in query.iter(app.world()) {
            if semantic.kind == crate::DeclarativeContainerKind::TableCell {
                if node.flex_grow == 3.0 && node.grid_column == bevy::ui::GridPlacement::span(3) {
                    spanned_found = true;
                }
                if node.flex_grow == 1.0 && node.grid_column == bevy::ui::GridPlacement::DEFAULT {
                    other_found = true;
                }
            }
        }
        assert!(
            spanned_found,
            "colspan=3 cell should have flex_grow 3 and grid_column span 3"
        );
        assert!(other_found, "regular cell should keep defaults");
    }

    #[test]
    fn grid_utilities_materialize_to_node() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <div class="grid grid-cols-3 grid-rows-2 grid-flow-col-dense"></div>
                <div class="grid grid-cols-[200px_1fr_auto] grid-rows-[100px_50%]"></div>
              </div>
            </template>
            "#,
        )
        .expect("grid utilities should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let mut query = app.world_mut().query::<&Node>();
        let nodes: Vec<Node> = query.iter(app.world()).cloned().collect();
        // Should have at least 3 nodes (root div + 2 grid divs) maybe plus host? We'll check that some node has grid_template
        let has_grid_cols_3 = nodes.iter().any(|n| n.grid_template_columns.len() == 3);
        assert!(has_grid_cols_3, "grid-cols-3 should produce 3 tracks");
        let has_arbitrary = nodes
            .iter()
            .any(|n| n.grid_template_columns.len() == 3 && n.grid_template_rows.len() == 2);
        assert!(
            has_arbitrary,
            "arbitrary grid-cols_[...] should materialize"
        );
        // check flow
        let has_dense = nodes
            .iter()
            .any(|n| n.grid_auto_flow == bevy::ui::GridAutoFlow::ColumnDense);
        assert!(has_dense, "grid-flow-col-dense should apply");
    }

    #[test]
    fn grid_placement_utilities_merge_and_apply() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <div class="grid grid-cols-4"><div class="col-start-1 col-span-2">a</div><div class="col-start-3 row-span-2">b</div></div>
              </div>
            </template>
            "#,
        )
        .expect("grid placement merge should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let mut query = app
            .world_mut()
            .query::<(&crate::runtime::state::DeclarativeContainerSemantic, &Node)>();
        // We need to check Node grid placements for children of grid; they are generic containers (div) not TableCell, so semantic Generic
        let mut found_start_span = false;
        let mut found_start = false;
        for (semantic, node) in query.iter(app.world()) {
            // look for nodes with placements
            if node.grid_column == bevy::ui::GridPlacement::start_span(1, 2) {
                found_start_span = true;
            }
            if node.grid_row == bevy::ui::GridPlacement::span(2) {
                found_start = true;
            }
            let _ = semantic;
        }
        // also directly query all Nodes without semantic filter
        let mut all_nodes = app.world_mut().query::<&Node>();
        for node in all_nodes.iter(app.world()) {
            if node.grid_column == bevy::ui::GridPlacement::start_span(1, 2) {
                found_start_span = true;
            }
            if node.grid_row == bevy::ui::GridPlacement::span(2) {
                found_start = true;
            }
        }
        assert!(
            found_start_span,
            "col-start-1 col-span-2 should merge to start_span"
        );
        assert!(found_start, "row-span-2 should apply");
    }

    #[test]
    fn complex_table_with_caption_and_grid_and_colspan_parses_and_materializes() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table class="flex flex-col w-[640px]">
                <caption>Caption {{ props.title }}</caption>
                <thead><tr class="grid grid-cols-[48px_1fr_84px_120px]"><th>#</th><th>Item</th><th>Count</th><th>Action</th></tr></thead>
                <tbody>
                  <template v-for="(item, index) in props.items">
                    <tr class="grid grid-cols-[48px_1fr_84px_120px]">
                      <td>{{ index }}</td>
                      <td :class="item.count > 3 ? 'bg-[#dbeafe]' : ''">{{ item.name }}</td>
                      <td><span v-if="item.count === 0">empty</span><span v-else>{{ item.count }}</span></td>
                      <td><button>Set busy</button></td>
                    </tr>
                  </template>
                  <tr class="grid grid-cols-[200px_1fr_96px]"><td colspan="3">footer {{ props.subtitle }}</td></tr>
                </tbody>
                <tfoot><tr class="grid grid-cols-4"><td>{{ props.items.length }}</td><td colspan="3">total</td></tr></tfoot>
              </table>
            </template>
            "#,
        )
        .expect("complex table should parse");
        // Should have caption, thead, tbody, tfoot
        let DeclarativeUiNode::Container { kind, children, .. } = &asset.root else {
            panic!("expected table");
        };
        assert_eq!(*kind, crate::DeclarativeContainerKind::Table);
        // children[0] is caption
        assert_eq!(children[0].children().unwrap().len(), 1); // rough check
        // materialize
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        let items = UiValue::list([
            UiValue::object([("name", UiValue::from("a")), ("count", UiValue::from(0))]),
            UiValue::object([("name", UiValue::from("b")), ("count", UiValue::from(5))]),
        ]);
        let root = UiValue::object([
            ("title", UiValue::from("t")),
            ("subtitle", UiValue::from("sub")),
            ("items", items),
        ]);
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default().with_root(root),
        );
        // Verify grid template applied for header row
        let mut nodes = app.world_mut().query::<&Node>();
        let has_grid_header = nodes
            .iter(app.world())
            .any(|n| n.grid_template_columns.len() == 4);
        assert!(has_grid_header, "header grid should have 4 columns");
        // Verify colspan 3 cell has span
        let mut spanned_found = false;
        for node in nodes.iter(app.world()) {
            if node.grid_column == bevy::ui::GridPlacement::span(3) && node.flex_grow == 3.0 {
                spanned_found = true;
            }
        }
        assert!(spanned_found, "colspan 3 should materialize with span");
    }

    #[test]
    fn class_override_for_grid_and_flex_on_cell() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table><tbody><tr><td colspan="3" class="flex-none col-span-1">override</td></tr></tbody></table>
            </template>
            "#,
        )
        .expect("override should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let mut query = app.world_mut().query::<&Node>();
        let mut found_override = false;
        for node in query.iter(app.world()) {
            if node.flex_grow == 0.0 && node.grid_column == bevy::ui::GridPlacement::span(1) {
                found_override = true;
            }
        }
        assert!(
            found_override,
            "class should override colspan defaults: flex-none and col-span-1"
        );
    }

    #[test]
    fn root_defaults_to_vertical_scroll_via_shell() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <main><div>hello</div></main>
            </template>
            "#,
        )
        .expect("shell default root asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let node = app
            .world()
            .get::<Node>(host)
            .expect("shell root should have Node");
        assert_eq!(
            node.overflow.y,
            bevy::ui::OverflowAxis::Scroll,
            "shell root without overflow-* should default to scroll_y"
        );
        assert_eq!(node.overflow.x, bevy::ui::OverflowAxis::Visible);
        assert_eq!(node.min_width, Val::Px(0.0));
        assert_eq!(node.min_height, Val::Px(0.0));
        assert_eq!(node.scrollbar_width, crate::style::scrollbar_width());
    }

    #[test]
    fn root_defaults_to_vertical_scroll_via_spawn() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <main><div>hello</div></main>
            </template>
            "#,
        )
        .expect("spawn default root asset should parse");
        let mut app = App::new();
        let asset_clone = asset.clone();
        app.add_systems(Startup, move |mut commands: Commands| {
            let parent = commands.spawn_empty().id();
            commands.entity(parent).with_children(|parent| {
                crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots(
                    parent,
                    &asset_clone,
                    DeclarativeUiBuildContext::default(),
                );
            });
        });
        app.update();
        let mut query = app.world_mut().query::<(&DeclarativeNodeId, &Node)>();
        let mut found = false;
        for (id, node) in query.iter(app.world()) {
            if id.0 == "0" {
                found = true;
                assert_eq!(
                    node.overflow.y,
                    bevy::ui::OverflowAxis::Scroll,
                    "spawn root without overflow-* should default to scroll_y"
                );
                assert_eq!(node.overflow.x, bevy::ui::OverflowAxis::Visible);
                assert_eq!(node.min_width, Val::Px(0.0));
                assert_eq!(node.min_height, Val::Px(0.0));
                assert_eq!(node.scrollbar_width, crate::style::scrollbar_width());
            }
        }
        assert!(found, "spawn root with id 0 should exist");
    }

    #[test]
    fn spawn_in_world_root_defaults_to_vertical_scroll() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <main><div>hello</div></main>
            </template>
            "#,
        )
        .expect("in_world root asset should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();
        app.world_mut()
            .entity_mut(parent)
            .with_related_entities::<ChildOf>(|related| {
                crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots_in_world(
                    related,
                    &asset,
                    DeclarativeUiBuildContext::default(),
                );
            });
        // Find child with NodeId 0
        let mut query = app.world_mut().query::<(&DeclarativeNodeId, &Node)>();
        let mut found = false;
        for (id, node) in query.iter(app.world()) {
            if id.0 == "0" {
                found = true;
                assert_eq!(node.overflow.x, bevy::ui::OverflowAxis::Visible);
                assert_eq!(node.overflow.y, bevy::ui::OverflowAxis::Scroll);
                assert_eq!(node.min_width, Val::Px(0.0));
                assert_eq!(node.min_height, Val::Px(0.0));
            }
        }
        assert!(found, "in_world root should default to scroll");
    }

    #[test]
    fn spawn_and_shell_root_scroll_consistent() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <main><section>content</section></main>
            </template>
            "#,
        )
        .expect("consistent root asset should parse");
        // shell path
        let mut app_shell = App::new();
        let host = app_shell.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app_shell.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let shell_node = app_shell
            .world()
            .get::<Node>(host)
            .expect("shell root node")
            .clone();
        // spawn path
        let mut app_spawn = App::new();
        let asset_clone = asset.clone();
        app_spawn.add_systems(Startup, move |mut commands: Commands| {
            let parent = commands.spawn_empty().id();
            commands.entity(parent).with_children(|parent| {
                crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots(
                    parent,
                    &asset_clone,
                    DeclarativeUiBuildContext::default(),
                );
            });
        });
        app_spawn.update();
        let mut query = app_spawn.world_mut().query::<(&DeclarativeNodeId, &Node)>();
        let mut spawn_node = None;
        for (id, node) in query.iter(app_spawn.world()) {
            if id.0 == "0" {
                spawn_node = Some(node.clone());
            }
        }
        let spawn_node = spawn_node.expect("spawn root node should exist");
        assert_eq!(
            shell_node.overflow.y, spawn_node.overflow.y,
            "spawn and shell root overflow.y should match"
        );
        assert_eq!(shell_node.overflow.x, spawn_node.overflow.x);
        assert_eq!(shell_node.min_width, spawn_node.min_width);
        assert_eq!(shell_node.min_height, spawn_node.min_height);
        assert_eq!(shell_node.scrollbar_width, spawn_node.scrollbar_width);
        assert_eq!(
            shell_node.overflow.y,
            bevy::ui::OverflowAxis::Scroll,
            "both should be Scroll for default"
        );
    }

    #[test]
    fn root_explicit_overflow_is_respected_via_shell() {
        let cases = [
            ("overflow-hidden", bevy::ui::OverflowAxis::Hidden),
            ("overflow-visible", bevy::ui::OverflowAxis::Visible),
            ("overflow-clip", bevy::ui::OverflowAxis::Clip),
            ("overflow-scroll", bevy::ui::OverflowAxis::Scroll),
        ];
        for (class, expected) in cases {
            let raw = format!(r#"<template><main class="{class}"><div>hi</div></main></template>"#);
            let asset =
                parse_declarative_ui_asset(&raw).expect("explicit overflow asset should parse");
            let mut app = App::new();
            let host = app.world_mut().spawn_empty().id();
            materialize_declarative_ui_shell_on_entity_in_world(
                &mut app.world_mut().entity_mut(host),
                &asset,
                DeclarativeUiBuildContext::default(),
            );
            let node = app.world().get::<Node>(host).expect("root node");
            assert_eq!(
                node.overflow.y, expected,
                "shell root class {} should keep y {:?} got {:?}",
                class, expected, node.overflow.y
            );
            assert_eq!(
                node.overflow.x, expected,
                "shell root class {} should keep x {:?} got {:?}",
                class, expected, node.overflow.x
            );
            // For hidden/visible/clip, min/scrollbar handling: hidden/visible/clip roots are not scroll containers,
            // so min_* should stay as styled (or default from style). For scroll case, it should keep scroll.
            if expected == bevy::ui::OverflowAxis::Scroll {
                assert_eq!(node.min_width, Val::Px(0.0));
                assert_eq!(node.min_height, Val::Px(0.0));
            }
        }
    }

    #[test]
    fn root_explicit_overflow_is_respected_via_spawn() {
        let cases = [
            ("overflow-hidden", bevy::ui::OverflowAxis::Hidden),
            ("overflow-visible", bevy::ui::OverflowAxis::Visible),
            ("overflow-clip", bevy::ui::OverflowAxis::Clip),
            ("overflow-scroll", bevy::ui::OverflowAxis::Scroll),
        ];
        for (class, expected) in cases {
            let raw = format!(r#"<template><main class="{class}"><div>hi</div></main></template>"#);
            let asset =
                parse_declarative_ui_asset(&raw).expect("explicit overflow asset should parse");
            let mut app = App::new();
            let asset_clone = asset.clone();
            let class_owned = class.to_string();
            app.add_systems(Startup, move |mut commands: Commands| {
                let parent = commands.spawn_empty().id();
                let asset_for_closure = asset_clone.clone();
                commands.entity(parent).with_children(|parent| {
                    crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots(
                        parent,
                        &asset_for_closure,
                        DeclarativeUiBuildContext::default(),
                    );
                });
                let _ = class_owned.clone();
            });
            app.update();
            let mut query = app.world_mut().query::<(&DeclarativeNodeId, &Node)>();
            let mut found = false;
            for (id, node) in query.iter(app.world()) {
                if id.0 == "0" {
                    found = true;
                    assert_eq!(
                        node.overflow.y, expected,
                        "spawn root class {} y mismatch: expected {:?} got {:?}",
                        class, expected, node.overflow.y
                    );
                    assert_eq!(
                        node.overflow.x, expected,
                        "spawn root class {} x mismatch: expected {:?} got {:?}",
                        class, expected, node.overflow.x
                    );
                }
            }
            assert!(found, "spawn root for class {} should exist", class);
        }
    }

    #[test]
    fn non_root_table_and_sections_do_not_auto_scroll() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <main>
                <table>
                  <thead><tr><th>H1</th><th>H2</th></tr></thead>
                  <tbody><tr><td>A</td><td>B</td></tr></tbody>
                  <tfoot><tr><td>F</td></tr></tfoot>
                </table>
              </main>
            </template>
            "#,
        )
        .expect("table non-root asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        // root should be scroll
        let root_node = app.world().get::<Node>(host).expect("root node");
        assert_eq!(
            root_node.overflow.y,
            bevy::ui::OverflowAxis::Scroll,
            "root main should default to scroll"
        );
        let mut query = app
            .world_mut()
            .query::<(&crate::runtime::state::DeclarativeContainerSemantic, &Node)>();
        for (semantic, node) in query.iter(app.world()) {
            match semantic.kind {
                crate::DeclarativeContainerKind::Table
                | crate::DeclarativeContainerKind::TableHead
                | crate::DeclarativeContainerKind::TableBody
                | crate::DeclarativeContainerKind::TableFoot
                | crate::DeclarativeContainerKind::TableRow
                | crate::DeclarativeContainerKind::TableCaption => {
                    assert_ne!(
                        node.overflow.y,
                        bevy::ui::OverflowAxis::Scroll,
                        "non-root section {:?} should not auto become scroll",
                        semantic.kind
                    );
                }
                crate::DeclarativeContainerKind::TableCell
                | crate::DeclarativeContainerKind::TableHeaderCell => {
                    // cells use flex defaults, not scroll
                    assert_ne!(
                        node.overflow.y,
                        bevy::ui::OverflowAxis::Scroll,
                        "cell should not auto scroll"
                    );
                }
                _ => {}
            }
        }
        // Also verify via spawn path that table sections are not scroll
        let mut app2 = App::new();
        let asset_clone = asset.clone();
        app2.add_systems(Startup, move |mut commands: Commands| {
            let parent = commands.spawn_empty().id();
            commands.entity(parent).with_children(|parent| {
                crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots(
                    parent,
                    &asset_clone,
                    DeclarativeUiBuildContext::default(),
                );
            });
        });
        app2.update();
        let mut query2 = app2
            .world_mut()
            .query::<(&crate::runtime::state::DeclarativeContainerSemantic, &Node)>();
        for (semantic, node) in query2.iter(app2.world()) {
            if matches!(
                semantic.kind,
                crate::DeclarativeContainerKind::Table
                    | crate::DeclarativeContainerKind::TableHead
                    | crate::DeclarativeContainerKind::TableBody
                    | crate::DeclarativeContainerKind::TableFoot
            ) {
                assert_ne!(
                    node.overflow.y,
                    bevy::ui::OverflowAxis::Scroll,
                    "spawn table section {:?} should not auto scroll",
                    semantic.kind
                );
            }
        }
    }

    #[test]
    fn root_configures_scroll_container_defaults() {
        // Verify the declarative root is configured for the existing scroll system.
        let asset =
            parse_declarative_ui_asset(r#"<template><main><div>hi</div></main></template>"#)
                .expect("materialize asset should parse");
        let mut app = App::new();
        let host = app.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(host),
            &asset,
            DeclarativeUiBuildContext::default(),
        );
        let node = app.world().get::<Node>(host).expect("root node");
        assert_eq!(
            node.overflow.y,
            bevy::ui::OverflowAxis::Scroll,
            "default root should be scroll_y before materialize"
        );
        assert_eq!(node.min_width, Val::Px(0.0));
        assert_eq!(node.min_height, Val::Px(0.0));
        assert_eq!(node.scrollbar_width, crate::style::scrollbar_width());
        // Explicit hidden root must NOT be a scroll container
        let hidden_asset = parse_declarative_ui_asset(
            r#"<template><main class="overflow-hidden"><div>hi</div></main></template>"#,
        )
        .expect("hidden asset");
        let mut app2 = App::new();
        let host2 = app2.world_mut().spawn_empty().id();
        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app2.world_mut().entity_mut(host2),
            &hidden_asset,
            DeclarativeUiBuildContext::default(),
        );
        let hidden_node = app2.world().get::<Node>(host2).expect("hidden root node");
        assert_eq!(
            hidden_node.overflow.y,
            bevy::ui::OverflowAxis::Hidden,
            "explicit overflow-hidden should keep Hidden"
        );
        assert_ne!(
            hidden_node.overflow.y,
            bevy::ui::OverflowAxis::Scroll,
            "hidden root should not be scroll"
        );
        // Also verify via spawn path that default root would be scroll container
        let mut app3 = App::new();
        let asset_clone = asset.clone();
        app3.add_systems(Startup, move |mut commands: Commands| {
            let parent = commands.spawn_empty().id();
            commands.entity(parent).with_children(|parent| {
                crate::runtime::spawn::spawn_declarative_ui_tree_collect_slots(
                    parent,
                    &asset_clone,
                    DeclarativeUiBuildContext::default(),
                );
            });
        });
        app3.update();
        let mut query = app3.world_mut().query::<(&DeclarativeNodeId, &Node)>();
        let mut found_scroll = false;
        for (id, node) in query.iter(app3.world()) {
            if id.0 == "0" {
                assert_eq!(node.overflow.y, bevy::ui::OverflowAxis::Scroll);
                found_scroll = true;
            }
        }
        assert!(found_scroll, "spawn root should be scroll container");
    }

    #[test]
    fn date_and_time_inputs_spawn_picker_builders_with_bindings() {
        use crate::runtime::state::{DeclarativeModelBinding, DeclarativeValueBinding};

        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <input type="date" name="dob" value="2024-01-15" />
                <input type="time" name="alarm" v-model="form.alarm" />
              </div>
            </template>
            "#,
        )
        .expect("pickers should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();

        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(parent),
            &asset,
            DeclarativeUiBuildContext::default().with_root(UiValue::object([(
                "form",
                UiValue::object([("alarm", UiValue::from("09:30"))]),
            )])),
        );

        let mut date_query = app
            .world_mut()
            .query::<(Entity, &beuvy_components::AddDatePicker)>();
        let date_builders: Vec<(Entity, String, String)> = date_query
            .iter(app.world())
            .map(|(entity, builder)| (entity, builder.name.clone(), builder.value.clone()))
            .collect();
        assert_eq!(date_builders.len(), 1);
        assert_eq!(date_builders[0].1, "dob");
        assert_eq!(date_builders[0].2, "2024-01-15");

        let mut time_query = app
            .world_mut()
            .query::<(Entity, &beuvy_components::AddTimePicker)>();
        let time_builders: Vec<(Entity, String, String)> = time_query
            .iter(app.world())
            .map(|(entity, builder)| (entity, builder.name.clone(), builder.value.clone()))
            .collect();
        assert_eq!(time_builders.len(), 1);
        assert_eq!(time_builders[0].1, "alarm");
        assert_eq!(time_builders[0].2, "09:30");

        // v-model entities carry both value and model bindings for dirty sync.
        let time_entity = time_builders[0].0;
        assert!(
            app.world()
                .get::<DeclarativeValueBinding>(time_entity)
                .is_some_and(|binding| binding.0 == "form.alarm")
        );
        assert!(
            app.world()
                .get::<DeclarativeModelBinding>(time_entity)
                .is_some()
        );
    }

    #[test]
    fn disabled_picker_spawns_with_disabled_marker() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <div>
                <input type="date" name="dob" disabled />
                <input type="time" name="alarm" />
              </div>
            </template>
            "#,
        )
        .expect("pickers should parse");
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();

        materialize_declarative_ui_shell_on_entity_in_world(
            &mut app.world_mut().entity_mut(parent),
            &asset,
            DeclarativeUiBuildContext::default(),
        );

        let mut date_query = app.world_mut().query::<(
            Entity,
            Has<DisabledButton>,
            &beuvy_components::AddDatePicker,
        )>();
        let date_markers: Vec<(String, bool)> = date_query
            .iter(app.world())
            .map(|(_, disabled, builder)| (builder.name.clone(), disabled))
            .collect();
        assert_eq!(date_markers, vec![("dob".to_string(), true)]);

        let mut time_query = app.world_mut().query::<(
            Entity,
            Has<DisabledButton>,
            &beuvy_components::AddTimePicker,
        )>();
        let time_markers: Vec<(String, bool)> = time_query
            .iter(app.world())
            .map(|(_, disabled, builder)| (builder.name.clone(), disabled))
            .collect();
        assert_eq!(time_markers, vec![("alarm".to_string(), false)]);
    }
}

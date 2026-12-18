use super::bindings::resolve_event_binding;
use super::context::{DeclarativeUiBuildContext, resolve_path};
use super::spawn::{child_matches_conditional_chain, spawn_declarative_ui_tree_inner};
use super::state::{
    DeclarativeEventBindings, DeclarativeLocalState, DeclarativeNodeId, DeclarativeUiRuntimeValues,
};
use crate::ast::{DeclarativeForEach, DeclarativeUiAsset, DeclarativeUiNode};
use crate::value::UiValue;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Component)]
pub(super) struct KeyedLists {
    context: DeclarativeUiBuildContext,
    siblings: Vec<Sibling>,
}

enum Sibling {
    Fixed(Entity),
    List(
        Box<DeclarativeUiAsset>,
        Vec<Row>,
        Option<std::sync::Arc<Vec<UiValue>>>,
    ),
}

struct Row {
    key: (Option<String>, usize),
    item: UiValue,
    roots: Vec<Entity>,
}

fn iteration(
    base: &DeclarativeUiBuildContext,
    spec: &DeclarativeForEach,
    item: &UiValue,
    index: usize,
) -> DeclarativeUiBuildContext {
    base.with_template_iteration(
        item.clone(),
        &spec.item_alias,
        spec.index_alias.as_deref(),
        index,
    )
}

fn row_key(
    context: &DeclarativeUiBuildContext,
    spec: &DeclarativeForEach,
    counts: &mut HashMap<Option<String>, usize>,
) -> (Option<String>, usize) {
    let key = spec
        .key_expr
        .as_deref()
        .and_then(|path| context.string(path));
    let count = counts.entry(key.clone()).or_default();
    *count += 1;
    (key, *count)
}

fn expand_row(
    children: &[DeclarativeUiNode],
    context: &DeclarativeUiBuildContext,
    spawn: &mut impl FnMut(&DeclarativeUiNode, DeclarativeUiBuildContext, bool) -> Entity,
    roots: &mut Vec<Entity>,
) {
    let mut matched = None;
    for child in children {
        if !child_matches_conditional_chain(child, context, &mut matched) {
            continue;
        }
        if let DeclarativeUiNode::Template {
            for_each, children, ..
        } = child
        {
            for (index, item) in context.template_items(&for_each.source).iter().enumerate() {
                expand_row(
                    children,
                    &iteration(context, for_each, item, index),
                    spawn,
                    roots,
                );
            }
        } else {
            roots.push(spawn(child, context.clone(), true));
        }
    }
}

pub(super) fn expand_children(
    asset: &DeclarativeUiAsset,
    children: &[DeclarativeUiNode],
    context: DeclarativeUiBuildContext,
    mut spawn: impl FnMut(&DeclarativeUiNode, DeclarativeUiBuildContext, bool) -> Entity,
) -> Option<KeyedLists> {
    let mut siblings = Vec::new();
    let mut matched = None;
    let mut keyed = false;
    for child in children {
        if !child_matches_conditional_chain(child, &context, &mut matched) {
            continue;
        }
        let DeclarativeUiNode::Template {
            for_each, children, ..
        } = child
        else {
            siblings.push(Sibling::Fixed(spawn(child, context.clone(), false)));
            continue;
        };
        let mut rows = Vec::new();
        let mut counts = HashMap::new();
        for (index, item) in context.template_items(&for_each.source).iter().enumerate() {
            let row = iteration(&context, for_each, item, index);
            let mut roots = Vec::new();
            expand_row(children, &row, &mut spawn, &mut roots);
            if for_each.key_expr.is_some() {
                rows.push(Row {
                    key: row_key(&row, for_each, &mut counts),
                    item: item.clone(),
                    roots,
                });
            } else {
                siblings.extend(roots.into_iter().map(Sibling::Fixed));
            }
        }
        if for_each.key_expr.is_some() {
            keyed = true;
            siblings.push(Sibling::List(
                Box::new(DeclarativeUiAsset {
                    root: child.clone(),
                    root_state: asset.root_state.clone(),
                    root_computed: asset.root_computed.clone(),
                }),
                rows,
                None,
            ));
        }
    }
    keyed.then_some(KeyedLists { context, siblings })
}

pub(super) fn source<'a>(
    values: &'a DeclarativeUiRuntimeValues,
    path: &str,
) -> Option<&'a UiValue> {
    let bare = path.strip_prefix("props.").unwrap_or(path);
    values.get(path).or_else(|| values.get(bare)).or_else(|| {
        let (head, tail) = bare.split_once('.')?;
        resolve_path(values.get(head)?, tail)
    })
}

impl Sibling {
    fn updated_source<'a>(&self, values: &'a DeclarativeUiRuntimeValues) -> Option<&'a UiValue> {
        let Self::List(asset, rows, last) = self else {
            return None;
        };
        let DeclarativeUiNode::Template { for_each, .. } = &asset.root else {
            unreachable!()
        };
        let value = source(values, &for_each.source)?;
        match value {
            UiValue::List(items)
                if last
                    .as_ref()
                    .is_some_and(|prior| std::sync::Arc::ptr_eq(prior, items)) =>
            {
                None
            }
            UiValue::List(_) => Some(value),
            _ if rows.is_empty() && last.is_none() => None,
            _ => Some(value),
        }
    }
}

fn structure_changed(
    children: &[DeclarativeUiNode],
    before: &DeclarativeUiBuildContext,
    after: &DeclarativeUiBuildContext,
) -> bool {
    let (mut old_chain, mut new_chain) = (None, None);
    for child in children {
        let active = child_matches_conditional_chain(child, after, &mut new_chain);
        if active != child_matches_conditional_chain(child, before, &mut old_chain) {
            return true;
        }
        if !active {
            continue;
        }
        match child {
            DeclarativeUiNode::Container { children, .. } => {
                if structure_changed(children, before, after) {
                    return true;
                }
            }
            DeclarativeUiNode::Template {
                for_each, children, ..
            } => {
                let items = after.template_items(&for_each.source);
                if before.template_items(&for_each.source) != items {
                    return true;
                }
                for (index, item) in items.iter().enumerate() {
                    if structure_changed(
                        children,
                        &iteration(before, for_each, item, index),
                        &iteration(after, for_each, item, index),
                    ) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

pub(super) fn sync_keyed_lists(
    mut commands: Commands,
    values: Res<DeclarativeUiRuntimeValues>,
    mut parents: Query<(Entity, &mut KeyedLists)>,
    hierarchy: Query<&ChildOf>,
    mut nodes: Query<(
        &DeclarativeNodeId,
        &mut DeclarativeLocalState,
        Option<&Children>,
    )>,
) {
    let mut retired = Vec::new();
    let mut pending = Vec::new();
    for (parent, lists) in &mut parents {
        if (values.is_changed() || lists.is_added())
            && lists
                .siblings
                .iter()
                .any(|sibling| sibling.updated_source(&values).is_some())
        {
            pending.push((hierarchy.iter_ancestors(parent).count(), parent));
        }
    }
    pending.sort_unstable();
    for (_, parent) in pending {
        let (_, mut lists) = parents.get_mut(parent).unwrap();
        let KeyedLists { context, siblings } = &mut *lists;
        if let Ok((_, locals, _)) = nodes.get(parent) {
            *context = context
                .clone()
                .with_local_state(locals.0.clone())
                .with_merged_local_state(context.local_state().clone());
        }
        let mut reordered = false;
        for sibling in siblings.iter_mut() {
            let Some(value) = sibling.updated_source(&values) else {
                continue;
            };
            let Sibling::List(asset, rows, last) = sibling else {
                continue;
            };
            let DeclarativeUiNode::Template {
                for_each, children, ..
            } = &asset.root
            else {
                unreachable!()
            };
            *last = match value {
                UiValue::List(items) => Some(items.clone()),
                _ => None,
            };
            let items = value.list_items().unwrap_or_default();
            if items.iter().eq(rows.iter().map(|row| &row.item)) {
                continue;
            }
            let mut old: HashMap<_, _> = rows
                .drain(..)
                .enumerate()
                .map(|(index, row)| (row.key.clone(), (index, row)))
                .collect();
            let mut counts = HashMap::new();
            for (index, item) in items.iter().enumerate() {
                let row_context = iteration(context, for_each, item, index);
                let key = row_key(&row_context, for_each, &mut counts);
                if let Some((previous, mut row)) = old.remove(&key) {
                    reordered |= previous != index;
                    if row.item == *item && (previous == index || for_each.index_alias.is_none()) {
                        rows.push(row);
                        continue;
                    }
                    let before = iteration(context, for_each, &row.item, previous);
                    if !structure_changed(children, &before, &row_context) {
                        row.item = item.clone();
                        for &root in &row.roots {
                            refresh(
                                root,
                                children,
                                &row_context,
                                for_each,
                                &mut nodes,
                                &mut commands,
                            );
                        }
                        rows.push(row);
                        continue;
                    }
                    retired.extend(row.roots);
                }
                reordered = true;
                let mut roots = Vec::new();
                commands.entity(parent).with_children(|target| {
                    expand_row(
                        children,
                        &row_context,
                        &mut |node, scope, _| {
                            spawn_declarative_ui_tree_inner(
                                target, asset, node, scope, None, false, false,
                            )
                        },
                        &mut roots,
                    );
                });
                rows.push(Row {
                    key,
                    item: item.clone(),
                    roots,
                });
            }
            for (_, row) in old.into_values() {
                retired.extend(row.roots);
            }
        }
        if reordered {
            let mut order = HashMap::new();
            for sibling in siblings {
                match sibling {
                    Sibling::Fixed(entity) => {
                        order.insert(*entity, order.len());
                    }
                    Sibling::List(_, rows, _) => {
                        for entity in rows.iter().flat_map(|row| &row.roots) {
                            order.insert(*entity, order.len());
                        }
                    }
                }
            }
            commands
                .entity(parent)
                .queue(move |mut entity: EntityWorldMut| {
                    if let Some(mut children) = entity.get_mut::<Children>() {
                        children.sort_by_key(|child| {
                            order.get(child).map(|index| index + 1).unwrap_or_default()
                        });
                    }
                });
        }
    }
    for root in retired {
        commands.entity(root).try_despawn();
    }
}

fn row_node<'a>(templates: &'a [DeclarativeUiNode], id: &str) -> Option<&'a DeclarativeUiNode> {
    templates.iter().find_map(|node| match node {
        DeclarativeUiNode::Template { children, .. } => row_node(children, id),
        _ => (node.node_id() == id).then_some(node),
    })
}

fn refresh(
    entity: Entity,
    templates: &[DeclarativeUiNode],
    context: &DeclarativeUiBuildContext,
    spec: &DeclarativeForEach,
    nodes: &mut Query<(
        &DeclarativeNodeId,
        &mut DeclarativeLocalState,
        Option<&Children>,
    )>,
    commands: &mut Commands,
) {
    let Ok((id, mut state, children)) = nodes.get_mut(entity) else {
        return;
    };
    let Some(node) = row_node(templates, &id.0) else {
        return;
    };
    for alias in std::iter::once(&spec.item_alias).chain(spec.index_alias.iter()) {
        state
            .0
            .insert(alias.clone(), context.local_state()[alias].clone());
    }
    let bindings = match node {
        DeclarativeUiNode::Container { event_bindings, .. }
        | DeclarativeUiNode::Button { event_bindings, .. }
        | DeclarativeUiNode::Link { event_bindings, .. }
        | DeclarativeUiNode::Input { event_bindings, .. }
        | DeclarativeUiNode::Select { event_bindings, .. }
        | DeclarativeUiNode::DatePicker { event_bindings, .. }
        | DeclarativeUiNode::TimePicker { event_bindings, .. } => event_bindings,
        _ => return,
    };
    if !bindings.is_empty() {
        let scope = context.clone().with_merged_local_state(state.0.clone());
        let resolved: Vec<_> = bindings
            .iter()
            .filter_map(|binding| resolve_event_binding(binding, &scope))
            .collect();
        if resolved.is_empty() {
            commands.entity(entity).remove::<DeclarativeEventBindings>();
        } else {
            commands
                .entity(entity)
                .insert(DeclarativeEventBindings(resolved));
        }
    }
    if let DeclarativeUiNode::Container {
        children: templates,
        ..
    } = node
        && let Some(children) = children
    {
        let descendants = children.to_vec();
        for child in descendants {
            refresh(child, templates, context, spec, nodes, commands);
        }
    }
}

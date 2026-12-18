use crate::ast::{
    DeclarativeClassBinding, DeclarativeConditionExpr, DeclarativeNodeStyleBinding,
    DeclarativeRefSource, DeclarativeRuntimeExpr, DeclarativeRuntimeStmt, DeclarativeSelectOption,
    DeclarativeUiTextContent, DeclarativeUiTextSegment,
};
use crate::runtime::state::{
    DeclarativeBindingDeps, DeclarativeBindingKind, DeclarativeClassBindings,
    DeclarativeDependencyIndex, DeclarativeDirtyBindings, DeclarativeDisabledExpr,
    DeclarativeImageAltBinding, DeclarativeImageSrcBinding, DeclarativeLinkHrefBinding,
    DeclarativeLocalState, DeclarativeNodeStyleBindingComponent, DeclarativeRefBinding,
    DeclarativeRefRects, DeclarativeRootComputedLocals, DeclarativeRootViewModel,
    DeclarativeSelectTextBindings, DeclarativeShowExpr, DeclarativeTextBinding,
    DeclarativeUiRuntimeValues, DeclarativeValueBinding,
};
use bevy::prelude::*;
use std::collections::BTreeSet;

pub(crate) fn index_native_bindings(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &crate::NativeBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Changed<crate::NativeBinding>,
    >,
) {
    for (entity, binding, existing) in &query {
        let paths = binding
            .props
            .values()
            .filter_map(|source| match source {
                crate::native::PropSource::Path(path) => {
                    Some(path.strip_prefix("props.").unwrap_or(path).to_owned())
                }
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        if paths.is_empty() {
            if let Some(deps) = existing {
                index.unregister(entity, DeclarativeBindingKind::Native, deps);
            }
            dirty.mark(DeclarativeBindingKind::Native, entity);
        } else {
            let deps =
                deps_for_entity(entity, &parents, &local_states, &roots).with_runtime_paths(paths);
            register_binding(
                entity,
                DeclarativeBindingKind::Native,
                deps,
                existing,
                &mut commands,
                &mut index,
                &mut dirty,
            );
        }
    }
}

pub(crate) fn index_text_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeTextBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeTextBinding>,
            Changed<DeclarativeTextBinding>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        register_binding(
            entity,
            DeclarativeBindingKind::Text,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_paths(text_content_paths(&binding.0)),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_select_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeSelectTextBindings,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeSelectTextBindings>,
            Changed<DeclarativeSelectTextBindings>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        let mut deps = deps_for_entity(entity, &parents, &local_states, &roots);
        for option in &binding.0 {
            deps.runtime_paths.extend(select_option_paths(option));
            if let Some(repeat) = &option.repeat {
                deps.runtime_paths.insert(repeat.source.clone());
            }
        }
        register_binding(
            entity,
            DeclarativeBindingKind::Select,
            deps,
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_visibility_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeShowExpr,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(Added<DeclarativeShowExpr>, Changed<DeclarativeShowExpr>)>,
    >,
) {
    for (entity, binding, existing) in &query {
        register_binding(
            entity,
            DeclarativeBindingKind::Visibility,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_paths(condition_expr_paths(&binding.0)),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_disabled_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeDisabledExpr,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeDisabledExpr>,
            Changed<DeclarativeDisabledExpr>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        register_binding(
            entity,
            DeclarativeBindingKind::Disabled,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_paths(condition_expr_paths(&binding.0)),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_style_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeNodeStyleBindingComponent,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeNodeStyleBindingComponent>,
            Changed<DeclarativeNodeStyleBindingComponent>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        let mut deps = deps_for_entity(entity, &parents, &local_states, &roots);
        deps.runtime_paths
            .extend(runtime_style_binding_paths(&binding.0));
        deps.ref_paths.extend(runtime_style_ref_paths(&binding.0));
        register_binding(
            entity,
            DeclarativeBindingKind::Style,
            deps,
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_class_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeClassBindings,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeClassBindings>,
            Changed<DeclarativeClassBindings>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        let mut deps = deps_for_entity(entity, &parents, &local_states, &roots);
        for class_binding in &binding.bindings {
            match class_binding {
                DeclarativeClassBinding::Conditional { condition, .. } => {
                    deps.runtime_paths.extend(condition_expr_paths(condition));
                }
                DeclarativeClassBinding::RuntimeExpr { expr } => {
                    deps.runtime_paths.extend(runtime_expr_paths(expr));
                    deps.ref_paths.extend(runtime_expr_ref_paths(expr));
                }
            }
        }
        register_binding(
            entity,
            DeclarativeBindingKind::Class,
            deps,
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_field_value_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeValueBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeValueBinding>,
            Changed<DeclarativeValueBinding>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        register_binding(
            entity,
            DeclarativeBindingKind::FieldValue,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_path(binding.0.clone()),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_image_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    src_query: Query<
        (
            Entity,
            &DeclarativeImageSrcBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeImageSrcBinding>,
            Changed<DeclarativeImageSrcBinding>,
        )>,
    >,
    alt_query: Query<
        (
            Entity,
            &DeclarativeImageAltBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeImageAltBinding>,
            Changed<DeclarativeImageAltBinding>,
        )>,
    >,
) {
    for (entity, binding, existing) in &src_query {
        register_binding(
            entity,
            DeclarativeBindingKind::Image,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_path(binding.0.clone()),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
    for (entity, binding, existing) in &alt_query {
        register_binding(
            entity,
            DeclarativeBindingKind::Image,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_path(binding.0.clone()),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_link_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeLinkHrefBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(
            Added<DeclarativeLinkHrefBinding>,
            Changed<DeclarativeLinkHrefBinding>,
        )>,
    >,
) {
    for (entity, binding, existing) in &query {
        register_binding(
            entity,
            DeclarativeBindingKind::Link,
            deps_for_entity(entity, &parents, &local_states, &roots)
                .with_runtime_path(binding.0.clone()),
            existing,
            &mut commands,
            &mut index,
            &mut dirty,
        );
    }
}

pub(crate) fn index_ref_binding_dependencies(
    mut commands: Commands,
    mut index: ResMut<DeclarativeDependencyIndex>,
    parents: Query<&ChildOf>,
    local_states: Query<(), With<DeclarativeLocalState>>,
    roots: Query<(), With<DeclarativeRootViewModel>>,
    query: Query<
        (
            Entity,
            &DeclarativeRefBinding,
            Option<&DeclarativeBindingDeps>,
        ),
        Or<(Added<DeclarativeRefBinding>, Changed<DeclarativeRefBinding>)>,
    >,
) {
    for (entity, binding, existing) in &query {
        let mut deps = deps_for_entity(entity, &parents, &local_states, &roots);
        if let DeclarativeRefSource::Binding(path) = &binding.0 {
            deps.runtime_paths.insert(path.clone());
        }
        if let Some(existing) = existing {
            index.unregister(entity, DeclarativeBindingKind::Text, existing);
        }
        commands.entity(entity).insert(deps);
    }
}

pub(crate) fn collect_declarative_dirty_bindings(
    values: Res<DeclarativeUiRuntimeValues>,
    ref_rects: Res<DeclarativeRefRects>,
    index: Res<DeclarativeDependencyIndex>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
    changed_local_states: Query<Entity, Changed<DeclarativeLocalState>>,
    changed_roots: Query<Entity, Changed<DeclarativeRootViewModel>>,
    changed_computed: Query<Entity, Changed<DeclarativeRootComputedLocals>>,
) {
    for path in values.changed_paths() {
        for (entity, kind) in index.runtime_path_entities(path) {
            dirty.mark(kind, entity);
        }
    }
    for ref_id in ref_rects.changed_refs() {
        for (entity, kind) in index.ref_path_entities(ref_id) {
            dirty.mark(kind, entity);
        }
    }
    for entity in &changed_local_states {
        for (binding_entity, kind) in index.local_owner_entities(entity) {
            dirty.mark(kind, binding_entity);
        }
    }
    for entity in &changed_roots {
        for (binding_entity, kind) in index.root_owner_entities(entity) {
            dirty.mark(kind, binding_entity);
        }
    }
    for entity in &changed_computed {
        for (binding_entity, kind) in index.root_owner_entities(entity) {
            dirty.mark(kind, binding_entity);
        }
    }
}

pub(crate) fn clear_declarative_binding_changes(
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    mut ref_rects: ResMut<DeclarativeRefRects>,
    mut dirty: ResMut<DeclarativeDirtyBindings>,
) {
    values.bypass_change_detection().clear_changed_paths();
    ref_rects.clear_changed_refs();
    dirty.clear();
}

trait DeclarativeBindingDepsExt {
    fn with_runtime_path(self, path: String) -> Self;
    fn with_runtime_paths(self, paths: BTreeSet<String>) -> Self;
}

impl DeclarativeBindingDepsExt for DeclarativeBindingDeps {
    fn with_runtime_path(mut self, path: String) -> Self {
        self.runtime_paths.insert(path);
        self
    }

    fn with_runtime_paths(mut self, paths: BTreeSet<String>) -> Self {
        self.runtime_paths.extend(paths);
        self
    }
}

fn register_binding(
    entity: Entity,
    kind: DeclarativeBindingKind,
    deps: DeclarativeBindingDeps,
    existing: Option<&DeclarativeBindingDeps>,
    commands: &mut Commands,
    index: &mut DeclarativeDependencyIndex,
    dirty: &mut DeclarativeDirtyBindings,
) {
    if let Some(existing) = existing {
        index.unregister(entity, kind, existing);
    }
    commands.entity(entity).insert(deps.clone());
    index.register(entity, kind, &deps);
    dirty.mark(kind, entity);
}

fn deps_for_entity(
    entity: Entity,
    parents: &Query<&ChildOf>,
    local_states: &Query<(), With<DeclarativeLocalState>>,
    roots: &Query<(), With<DeclarativeRootViewModel>>,
) -> DeclarativeBindingDeps {
    DeclarativeBindingDeps {
        local_owner: nearest_owner(entity, parents, local_states),
        root_owner: nearest_owner(entity, parents, roots),
        ..Default::default()
    }
}

fn nearest_owner<T: bevy::ecs::query::QueryFilter>(
    mut entity: Entity,
    parents: &Query<&ChildOf>,
    query: &Query<(), T>,
) -> Option<Entity> {
    loop {
        if query.contains(entity) {
            return Some(entity);
        }
        let Ok(parent) = parents.get(entity) else {
            return None;
        };
        entity = parent.parent();
    }
}

fn text_content_paths(content: &DeclarativeUiTextContent) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    match content {
        DeclarativeUiTextContent::Static { .. } => {}
        DeclarativeUiTextContent::Bind { path } => {
            paths.insert(path.clone());
        }
        DeclarativeUiTextContent::Segments { segments } => {
            for segment in segments {
                if let DeclarativeUiTextSegment::Bind { path } = segment {
                    paths.insert(path.clone());
                }
            }
        }
        DeclarativeUiTextContent::I18n { key, .. } => {
            if let crate::ast::DeclarativeTextKeySource::Binding(path) = key {
                paths.insert(path.clone());
            }
        }
    }
    paths
}

fn select_option_paths(option: &DeclarativeSelectOption) -> BTreeSet<String> {
    let mut paths = text_content_paths(&option.content);
    if let Some(path) = &option.value_binding {
        paths.insert(path.clone());
    }
    if let Some(expr) = &option.disabled_expr {
        paths.extend(condition_expr_paths(expr));
    }
    match &option.conditional {
        crate::ast::DeclarativeConditional::If(expr)
        | crate::ast::DeclarativeConditional::ElseIf(expr) => {
            paths.extend(condition_expr_paths(expr));
        }
        crate::ast::DeclarativeConditional::Always | crate::ast::DeclarativeConditional::Else => {}
    }
    paths
}

fn condition_expr_paths(expr: &DeclarativeConditionExpr) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    match expr {
        DeclarativeConditionExpr::Binding(path) => {
            paths.insert(path.clone());
        }
        DeclarativeConditionExpr::Equals { name, .. } => {
            paths.insert(name.clone());
        }
    }
    paths
}

fn runtime_style_binding_paths(binding: &DeclarativeNodeStyleBinding) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    if let Some(expr) = &binding.left {
        paths.extend(runtime_expr_paths(expr));
    }
    if let Some(expr) = &binding.top {
        paths.extend(runtime_expr_paths(expr));
    }
    paths
}

fn runtime_style_ref_paths(binding: &DeclarativeNodeStyleBinding) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    if let Some(expr) = &binding.left {
        paths.extend(runtime_expr_ref_paths(expr));
    }
    if let Some(expr) = &binding.top {
        paths.extend(runtime_expr_ref_paths(expr));
    }
    paths
}

fn runtime_expr_paths(expr: &DeclarativeRuntimeExpr) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    collect_runtime_expr_paths(expr, &mut paths);
    paths
}

fn runtime_expr_ref_paths(expr: &DeclarativeRuntimeExpr) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    collect_runtime_expr_ref_paths(expr, &mut paths);
    paths
}

fn collect_runtime_expr_paths(expr: &DeclarativeRuntimeExpr, paths: &mut BTreeSet<String>) {
    match expr {
        DeclarativeRuntimeExpr::BindingPath(path) => {
            paths.insert(path.clone());
        }
        DeclarativeRuntimeExpr::GetBoundingClientRect { target_path } => {
            paths.insert(target_path.clone());
        }
        DeclarativeRuntimeExpr::FieldAccess { base, .. } => collect_runtime_expr_paths(base, paths),
        DeclarativeRuntimeExpr::UnaryNot { expr } => collect_runtime_expr_paths(expr, paths),
        DeclarativeRuntimeExpr::Binary { left, right, .. } => {
            collect_runtime_expr_paths(left, paths);
            collect_runtime_expr_paths(right, paths);
        }
        DeclarativeRuntimeExpr::ArrayLiteral(items) => {
            for item in items {
                collect_runtime_expr_paths(item, paths);
            }
        }
        DeclarativeRuntimeExpr::ObjectLiteral(fields) => {
            for (_, expr) in fields {
                collect_runtime_expr_paths(expr, paths);
            }
        }
        DeclarativeRuntimeExpr::MathMin { args } | DeclarativeRuntimeExpr::MathMax { args } => {
            for arg in args {
                collect_runtime_expr_paths(arg, paths);
            }
        }
        DeclarativeRuntimeExpr::Conditional {
            condition,
            then_expr,
            else_expr,
        } => {
            collect_runtime_expr_paths(condition, paths);
            collect_runtime_expr_paths(then_expr, paths);
            collect_runtime_expr_paths(else_expr, paths);
        }
        DeclarativeRuntimeExpr::Block(statements) => {
            for statement in statements {
                collect_runtime_stmt_paths(statement, paths);
            }
        }
        DeclarativeRuntimeExpr::AnchorPopup {
            anchor_rect,
            shell_rect,
            popup_width,
            popup_min_height,
            gap,
            margin,
        } => {
            for expr in [
                anchor_rect,
                shell_rect,
                popup_width,
                popup_min_height,
                gap,
                margin,
            ] {
                collect_runtime_expr_paths(expr, paths);
            }
        }
        DeclarativeRuntimeExpr::Literal(_) | DeclarativeRuntimeExpr::NumberLiteral(_) => {}
    }
}

fn collect_runtime_stmt_paths(stmt: &DeclarativeRuntimeStmt, paths: &mut BTreeSet<String>) {
    match stmt {
        DeclarativeRuntimeStmt::Const { expr, .. } | DeclarativeRuntimeStmt::Return(expr) => {
            collect_runtime_expr_paths(expr, paths);
        }
        DeclarativeRuntimeStmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            collect_runtime_expr_paths(condition, paths);
            for stmt in then_branch {
                collect_runtime_stmt_paths(stmt, paths);
            }
            for stmt in else_branch {
                collect_runtime_stmt_paths(stmt, paths);
            }
        }
    }
}

fn collect_runtime_expr_ref_paths(expr: &DeclarativeRuntimeExpr, refs: &mut BTreeSet<String>) {
    match expr {
        DeclarativeRuntimeExpr::GetBoundingClientRect { target_path } => {
            refs.insert(target_path.clone());
        }
        DeclarativeRuntimeExpr::FieldAccess { base, .. } => {
            collect_runtime_expr_ref_paths(base, refs)
        }
        DeclarativeRuntimeExpr::UnaryNot { expr } => collect_runtime_expr_ref_paths(expr, refs),
        DeclarativeRuntimeExpr::Binary { left, right, .. } => {
            collect_runtime_expr_ref_paths(left, refs);
            collect_runtime_expr_ref_paths(right, refs);
        }
        DeclarativeRuntimeExpr::ArrayLiteral(items) => {
            for item in items {
                collect_runtime_expr_ref_paths(item, refs);
            }
        }
        DeclarativeRuntimeExpr::ObjectLiteral(fields) => {
            for (_, expr) in fields {
                collect_runtime_expr_ref_paths(expr, refs);
            }
        }
        DeclarativeRuntimeExpr::MathMin { args } | DeclarativeRuntimeExpr::MathMax { args } => {
            for arg in args {
                collect_runtime_expr_ref_paths(arg, refs);
            }
        }
        DeclarativeRuntimeExpr::Conditional {
            condition,
            then_expr,
            else_expr,
        } => {
            collect_runtime_expr_ref_paths(condition, refs);
            collect_runtime_expr_ref_paths(then_expr, refs);
            collect_runtime_expr_ref_paths(else_expr, refs);
        }
        DeclarativeRuntimeExpr::Block(statements) => {
            for statement in statements {
                collect_runtime_stmt_ref_paths(statement, refs);
            }
        }
        DeclarativeRuntimeExpr::AnchorPopup {
            anchor_rect,
            shell_rect,
            popup_width,
            popup_min_height,
            gap,
            margin,
        } => {
            for expr in [
                anchor_rect,
                shell_rect,
                popup_width,
                popup_min_height,
                gap,
                margin,
            ] {
                collect_runtime_expr_ref_paths(expr, refs);
            }
        }
        DeclarativeRuntimeExpr::BindingPath(_)
        | DeclarativeRuntimeExpr::Literal(_)
        | DeclarativeRuntimeExpr::NumberLiteral(_) => {}
    }
}

fn collect_runtime_stmt_ref_paths(stmt: &DeclarativeRuntimeStmt, refs: &mut BTreeSet<String>) {
    match stmt {
        DeclarativeRuntimeStmt::Const { expr, .. } | DeclarativeRuntimeStmt::Return(expr) => {
            collect_runtime_expr_ref_paths(expr, refs);
        }
        DeclarativeRuntimeStmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            collect_runtime_expr_ref_paths(condition, refs);
            for stmt in then_branch {
                collect_runtime_stmt_ref_paths(stmt, refs);
            }
            for stmt in else_branch {
                collect_runtime_stmt_ref_paths(stmt, refs);
            }
        }
    }
}

use crate::ast::{
    DeclarativeClassBinding, DeclarativeComputedLocal, DeclarativeConditionExpr,
    DeclarativeContainerKind, DeclarativeEventKind, DeclarativeLiteral,
    DeclarativeNodeStyleBinding, DeclarativeRefSource, DeclarativeRuntimeExpr,
    DeclarativeSelectOption, DeclarativeUiAsset, DeclarativeUiTextContent,
};
use crate::value::UiValue;
use beuvy_runtime::input::InputRuntimeValue;
use bevy::input::mouse::MouseScrollUnit;
use bevy::prelude::*;
use bevy_localization::TextKey;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Component, Debug, Clone)]
pub struct DeclarativeTextBinding(pub DeclarativeUiTextContent);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeImageSrcBinding(pub String);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeImageAltBinding(pub String);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeLinkHrefBinding(pub String);

#[derive(Component, Debug, Clone)]
pub struct DeclarativeSelectTextBindings(pub Vec<DeclarativeSelectOption>);

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeRootViewModel(pub UiValue);

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeRootComputedLocals(pub HashMap<String, DeclarativeRuntimeExpr>);

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeShowExpr(pub DeclarativeConditionExpr);

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeDisabledExpr(pub DeclarativeConditionExpr);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeValueBinding(pub String);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeModelBinding;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeCheckedBinding(pub String);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeRefBinding(pub DeclarativeRefSource);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeLabelForTarget(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclarativeLabelNode;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeNodeStyleBindingComponent(pub DeclarativeNodeStyleBinding);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeResolvedRef(pub String);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeEventBindings(pub Vec<ResolvedDeclarativeEventBinding>);

#[derive(Debug, Clone, PartialEq)]
pub enum DeclarativeEventData {
    Native {
        name: &'static str,
    },
    Activate,
    Input {
        value: String,
        runtime_value: InputRuntimeValue,
    },
    Change {
        value: String,
    },
    Scroll {
        scroll_x: f32,
        scroll_y: f32,
    },
    Wheel {
        delta_x: f32,
        delta_y: f32,
        unit: MouseScrollUnit,
    },
    Submit {
        values: HashMap<String, UiValue>,
    },
    Reset,
}

#[derive(Message, Debug, Clone, PartialEq)]
pub struct DeclarativeActionMessage {
    pub entity: Entity,
    pub node_id: String,
    pub kind: DeclarativeEventKind,
    pub action_id: String,
    pub params: BTreeMap<String, String>,
    pub event_data: DeclarativeEventData,
}

#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct DeclarativeLocalState(pub HashMap<String, UiValue>);

#[derive(Component, Debug, Clone)]
pub struct DeclarativeRootUiAsset(pub Handle<DeclarativeUiAsset>);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeNodeId(pub String);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeContainerSemantic {
    pub kind: DeclarativeContainerKind,
    pub label_for: Option<String>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeExplicitDisabled(pub bool);

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeFieldsetState {
    pub explicit_disabled: bool,
    pub disabled_expr: Option<DeclarativeConditionExpr>,
    pub expr_disabled: bool,
    pub resolved_disabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeclarativeBindingKind {
    Native,
    Visibility,
    Text,
    Select,
    Class,
    Style,
    Disabled,
    FieldValue,
    Image,
    Link,
}

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeBindingDeps {
    pub runtime_paths: BTreeSet<String>,
    pub ref_paths: BTreeSet<String>,
    pub local_owner: Option<Entity>,
    pub root_owner: Option<Entity>,
}

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeTextBindingState {
    pub last: Option<DeclarativeResolvedText>,
}

#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct DeclarativeNodeStyleBindingState {
    pub last_left: Option<f64>,
    pub last_top: Option<f64>,
}

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeImageBindingState {
    pub last_src: Option<String>,
    pub last_alt: Option<String>,
}

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeLinkBindingState {
    pub last_href: Option<String>,
}

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeClassBindingObserverState;

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeSelectBindingState {
    pub last: Vec<DeclarativeResolvedSelectOption>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeResolvedText {
    pub plain: String,
    pub localized_text: Option<TextKey>,
    pub localized_args: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclarativeResolvedSelectOption {
    pub value: String,
    pub text: DeclarativeResolvedText,
    pub disabled: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeConditionalChainState {
    pub start_index: usize,
    pub end_index: usize,
    pub active_branch_index: Option<usize>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DeclarativeConditionalSubtree {
    pub container_node_id: String,
    pub chains: Vec<DeclarativeConditionalChainState>,
}

#[derive(Component, Debug, Clone)]
pub struct DeclarativeAppliedTemplateHotReload {
    pub handle: Handle<DeclarativeUiAsset>,
    pub asset: DeclarativeUiAsset,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeOnClickAssignment {
    pub name: String,
    pub value: DeclarativeLiteral,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct DeclarativeClassBindings {
    pub base_class: String,
    pub bindings: Vec<DeclarativeClassBinding>,
    pub resolved_class: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDeclarativeEventBinding {
    pub kind: DeclarativeEventKind,
    pub action_id: String,
    pub params: BTreeMap<String, String>,
}

#[derive(Component, Debug, Clone)]
pub struct DeclarativeUiSlot;

#[allow(dead_code)]
#[derive(Message, Debug, Clone)]
pub struct DeclarativeFormSubmitMessage {
    pub entity: Entity,
    pub values: HashMap<String, UiValue>,
}

#[allow(dead_code)]
#[derive(Message, Debug, Clone)]
pub struct DeclarativeFormResetMessage {
    pub entity: Entity,
}

#[derive(Debug, Clone)]
pub struct DeclarativeUiSlots {
    shell_path: &'static str,
    slots: HashMap<String, Entity>,
}

impl DeclarativeUiSlots {
    pub(crate) fn new(shell_path: &'static str, slots: HashMap<String, Entity>) -> Self {
        Self { shell_path, slots }
    }

    pub fn required(&self, name: &'static str) -> Entity {
        self.slots
            .get(name)
            .copied()
            .unwrap_or_else(|| panic!("{} requires {name} slot", self.shell_path))
    }
}

#[derive(Resource, Debug, Default, Clone)]
pub struct DeclarativeUiRuntimeValues {
    values: HashMap<String, UiValue>,
    changed_paths: BTreeSet<String>,
}

impl DeclarativeUiRuntimeValues {
    pub fn set(&mut self, path: impl Into<String>, value: impl Into<UiValue>) {
        let path = path.into();
        let value = value.into();
        let changed = self.values.get(&path) != Some(&value);
        self.values.insert(path.clone(), value);
        if changed {
            self.changed_paths.insert(path);
        }
    }

    pub fn get(&self, path: &str) -> Option<&UiValue> {
        self.values.get(path)
    }

    pub fn changed_paths(&self) -> &BTreeSet<String> {
        &self.changed_paths
    }

    pub fn clear_changed_paths(&mut self) {
        self.changed_paths.clear();
    }
}

#[derive(Resource, Debug, Default, Clone)]
pub struct DeclarativeRefRects {
    rects: HashMap<String, UiValue>,
    changed_refs: BTreeSet<String>,
}

impl DeclarativeRefRects {
    pub fn set_rect(&mut self, ref_id: impl Into<String>, rect: UiValue) {
        let ref_id = ref_id.into();
        let changed = self.rects.get(&ref_id) != Some(&rect);
        self.rects.insert(ref_id.clone(), rect);
        if changed {
            self.changed_refs.insert(ref_id);
        }
    }

    pub fn get_rect(&self, ref_id: &str) -> Option<&UiValue> {
        self.rects.get(ref_id)
    }

    pub fn clear(&mut self) {
        self.rects.clear();
        self.changed_refs.clear();
    }

    pub fn changed_refs(&self) -> &BTreeSet<String> {
        &self.changed_refs
    }

    pub fn clear_changed_refs(&mut self) {
        self.changed_refs.clear();
    }
}

#[derive(Resource, Debug, Default, Clone)]
pub struct DeclarativeDependencyIndex {
    runtime_paths: HashMap<String, HashSet<(Entity, DeclarativeBindingKind)>>,
    ref_paths: HashMap<String, HashSet<(Entity, DeclarativeBindingKind)>>,
    local_owners: HashMap<Entity, HashSet<(Entity, DeclarativeBindingKind)>>,
    root_owners: HashMap<Entity, HashSet<(Entity, DeclarativeBindingKind)>>,
}

impl DeclarativeDependencyIndex {
    pub(super) fn prune_despawned(
        mut removed: RemovedComponents<DeclarativeBindingDeps>,
        mut index: ResMut<Self>,
        bindings: Query<(), With<DeclarativeBindingDeps>>,
    ) {
        if removed.is_empty() {
            return;
        }
        removed.clear();
        let keep = |items: &mut HashSet<(Entity, DeclarativeBindingKind)>| {
            items.retain(|(entity, _)| bindings.contains(*entity));
            !items.is_empty()
        };
        index.runtime_paths.retain(|_, items| keep(items));
        index.ref_paths.retain(|_, items| keep(items));
        index.local_owners.retain(|_, items| keep(items));
        index.root_owners.retain(|_, items| keep(items));
    }

    pub fn register(
        &mut self,
        entity: Entity,
        kind: DeclarativeBindingKind,
        deps: &DeclarativeBindingDeps,
    ) {
        for path in &deps.runtime_paths {
            self.runtime_paths
                .entry(path.clone())
                .or_default()
                .insert((entity, kind));
        }
        for path in &deps.ref_paths {
            self.ref_paths
                .entry(path.clone())
                .or_default()
                .insert((entity, kind));
        }
        if let Some(owner) = deps.local_owner {
            self.local_owners
                .entry(owner)
                .or_default()
                .insert((entity, kind));
        }
        if let Some(owner) = deps.root_owner {
            self.root_owners
                .entry(owner)
                .or_default()
                .insert((entity, kind));
        }
    }

    pub fn unregister(
        &mut self,
        entity: Entity,
        kind: DeclarativeBindingKind,
        deps: &DeclarativeBindingDeps,
    ) {
        for path in &deps.runtime_paths {
            if let Some(items) = self.runtime_paths.get_mut(path) {
                items.remove(&(entity, kind));
                if items.is_empty() {
                    self.runtime_paths.remove(path);
                }
            }
        }
        for path in &deps.ref_paths {
            if let Some(items) = self.ref_paths.get_mut(path) {
                items.remove(&(entity, kind));
                if items.is_empty() {
                    self.ref_paths.remove(path);
                }
            }
        }
        if let Some(owner) = deps.local_owner
            && let Some(items) = self.local_owners.get_mut(&owner)
        {
            items.remove(&(entity, kind));
            if items.is_empty() {
                self.local_owners.remove(&owner);
            }
        }
        if let Some(owner) = deps.root_owner
            && let Some(items) = self.root_owners.get_mut(&owner)
        {
            items.remove(&(entity, kind));
            if items.is_empty() {
                self.root_owners.remove(&owner);
            }
        }
    }

    pub fn runtime_path_entities(
        &self,
        path: &str,
    ) -> impl Iterator<Item = (Entity, DeclarativeBindingKind)> + '_ {
        self.runtime_paths
            .get(path)
            .into_iter()
            .flat_map(|items| items.iter().copied())
    }

    pub fn ref_path_entities(
        &self,
        path: &str,
    ) -> impl Iterator<Item = (Entity, DeclarativeBindingKind)> + '_ {
        self.ref_paths
            .get(path)
            .into_iter()
            .flat_map(|items| items.iter().copied())
    }

    pub fn local_owner_entities(
        &self,
        owner: Entity,
    ) -> impl Iterator<Item = (Entity, DeclarativeBindingKind)> + '_ {
        self.local_owners
            .get(&owner)
            .into_iter()
            .flat_map(|items| items.iter().copied())
    }

    pub fn root_owner_entities(
        &self,
        owner: Entity,
    ) -> impl Iterator<Item = (Entity, DeclarativeBindingKind)> + '_ {
        self.root_owners
            .get(&owner)
            .into_iter()
            .flat_map(|items| items.iter().copied())
    }
}

#[derive(Resource, Debug, Default, Clone)]
pub struct DeclarativeDirtyBindings {
    by_kind: HashMap<DeclarativeBindingKind, HashSet<Entity>>,
}

impl DeclarativeDirtyBindings {
    pub fn mark(&mut self, kind: DeclarativeBindingKind, entity: Entity) {
        self.by_kind.entry(kind).or_default().insert(entity);
    }

    pub fn mark_many(
        &mut self,
        kind: DeclarativeBindingKind,
        entities: impl IntoIterator<Item = Entity>,
    ) {
        let bucket = self.by_kind.entry(kind).or_default();
        for entity in entities {
            bucket.insert(entity);
        }
    }

    pub fn entities(&self, kind: DeclarativeBindingKind) -> impl Iterator<Item = Entity> + '_ {
        self.by_kind
            .get(&kind)
            .into_iter()
            .flat_map(|items| items.iter().copied())
    }

    pub fn clear(&mut self) {
        self.by_kind.clear();
    }
}

impl From<&[DeclarativeComputedLocal]> for DeclarativeRootComputedLocals {
    fn from(value: &[DeclarativeComputedLocal]) -> Self {
        Self(
            value
                .iter()
                .map(|local| (local.name.clone(), local.expr.clone()))
                .collect(),
        )
    }
}

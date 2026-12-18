use crate::{NativeComponentSpec, NativeProp, NativePropKind, Progress, UiValue};
use bevy::prelude::*;
use std::{
    any::TypeId,
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NativeUiSet {
    SyncProps,
    DispatchEvents,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeSlot(pub &'static str);

#[derive(Message, Clone, Copy, Debug)]
pub struct NativeUiEvent {
    pub entity: Entity,
    pub name: &'static str,
}

pub trait NativeUiComponent: Component {
    const SPEC: NativeComponentSpec;
    fn from_props(props: &NativeProps) -> Self;
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct NativeProps(pub(crate) BTreeMap<&'static str, UiValue>);

impl NativeProps {
    pub fn number(&self, name: &str) -> Option<f64> {
        self.0.get(name)?.number()
    }
    pub fn boolean(&self, name: &str) -> Option<bool> {
        self.0.get(name)?.bool()
    }
    pub fn string(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.text()
    }
}

#[derive(Clone, Debug)]
pub(crate) enum PropSource {
    Literal(UiValue),
    Path(String),
}

#[derive(Component, Clone, Debug)]
pub struct NativeBinding {
    pub(crate) spec: NativeComponentSpec,
    pub(crate) props: BTreeMap<&'static str, PropSource>,
    pub(crate) actions: BTreeMap<&'static str, crate::DeclarativeEventBinding>,
}

#[derive(Clone, Copy)]
struct Registration {
    spec: NativeComponentSpec,
    id: TypeId,
    insert: fn(&mut EntityCommands, &NativeProps),
}

#[derive(Resource, Clone)]
pub struct NativeRegistry(Arc<RwLock<BTreeMap<&'static str, Registration>>>);

impl Default for NativeRegistry {
    fn default() -> Self {
        let registry = Self(Default::default());
        registry.register::<Progress>().unwrap();
        crate::drag::register(&registry);
        crate::transition::register(&registry);
        registry.register::<crate::VirtualList>().unwrap();
        registry.register::<crate::VirtualGrid>().unwrap();
        crate::controls::register(&registry);
        crate::floating::register(&registry);
        registry
            .register::<beuvy_runtime::navigation::FocusScope>()
            .unwrap();
        registry
            .register::<beuvy_runtime::overlay::Overlay>()
            .unwrap();
        registry
    }
}

impl NativeRegistry {
    pub fn register<T: NativeUiComponent>(&self) -> Result<(), String> {
        T::SPEC.validate()?;
        let mut entries = self.0.write().unwrap();
        if let Some(existing) = entries.get(T::SPEC.name) {
            return if existing.id == TypeId::of::<T>() {
                Ok(())
            } else {
                Err(format!("duplicate native component {}", T::SPEC.name))
            };
        }
        entries.insert(
            T::SPEC.name,
            Registration {
                spec: T::SPEC,
                id: TypeId::of::<T>(),
                insert: |entity, props| {
                    entity.insert(T::from_props(props));
                },
            },
        );
        Ok(())
    }

    pub fn specs(&self) -> Vec<NativeComponentSpec> {
        self.0.read().unwrap().values().map(|r| r.spec).collect()
    }

    pub fn spec(&self, name: &str) -> Option<NativeComponentSpec> {
        self.0.read().unwrap().get(name).map(|r| r.spec)
    }

    pub(crate) fn apply(
        &self,
        entity: &mut EntityCommands,
        spec: NativeComponentSpec,
        props: NativeProps,
    ) {
        let registration = self.0.read().unwrap().get(spec.name).copied();
        if let Some(entry) = registration.filter(|r| r.spec == spec) {
            (entry.insert)(entity, &props);
            entity.insert(props);
        } else {
            warn!("Missing or incompatible native component {}", spec.name);
        }
    }
}

pub trait NativeUiAppExt {
    fn register_ui_component<T: NativeUiComponent>(&mut self) -> &mut Self;
}

impl NativeUiAppExt for App {
    fn register_ui_component<T: NativeUiComponent>(&mut self) -> &mut Self {
        self.init_resource::<NativeRegistry>();
        self.world()
            .resource::<NativeRegistry>()
            .register::<T>()
            .unwrap();
        self
    }
}

impl NativeUiComponent for Progress {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "Progress",
        events: &[],
        slots: &[],
        props: &[
            NativeProp {
                name: "value",
                kind: NativePropKind::Number,
                required: true,
                default: None,
            },
            NativeProp {
                name: "max",
                kind: NativePropKind::Number,
                required: false,
                default: Some("100"),
            },
        ],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self::new(
            props.number("value").unwrap() as f32,
            props.number("max").unwrap() as f32,
        )
    }
}

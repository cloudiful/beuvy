use crate::action::{UiAction, UiActionRequest};
use crate::registry::{UiRefEntry, UiRefRegistry};
use crate::selector::UiSelector;
use crate::snapshot::{UiSnapshot, build_snapshot};
use bevy::prelude::*;

/// Ergonomic, reusable handle for one [`UiSelector`].
///
/// Actions queue a [`UiActionRequest`] message that [`UiAutomationPlugin`](crate::UiAutomationPlugin)
/// applies on the next `Update`; `snapshot` reads the current world synchronously.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UiHandle {
    selector: UiSelector,
}

impl UiHandle {
    pub fn new(selector: UiSelector) -> Self {
        Self { selector }
    }

    pub fn from_ref_id(ref_id: impl Into<String>) -> Self {
        Self::new(UiSelector::ref_id(ref_id))
    }

    pub fn from_test_id(test_id: impl Into<String>) -> Self {
        Self::new(UiSelector::test_id(test_id))
    }

    pub fn selector(&self) -> &UiSelector {
        &self.selector
    }

    pub fn resolve<'w>(&self, world: &'w World) -> Option<&'w UiRefEntry> {
        world.get_resource::<UiRefRegistry>()?.find(&self.selector)
    }

    pub fn is_present(&self, world: &World) -> bool {
        self.resolve(world).is_some()
    }

    pub fn activate(&self, world: &mut World) {
        self.queue(world, UiAction::Activate);
    }

    pub fn open(&self, world: &mut World) {
        self.queue(world, UiAction::Open);
    }

    pub fn close(&self, world: &mut World) {
        self.queue(world, UiAction::Close);
    }

    pub fn select(&self, world: &mut World, value: impl Into<String>) {
        self.queue(
            world,
            UiAction::Select {
                value: value.into(),
            },
        );
    }

    pub fn set_value(&self, world: &mut World, value: impl Into<String>) {
        self.queue(
            world,
            UiAction::SetValue {
                value: value.into(),
            },
        );
    }

    pub fn type_text(&self, world: &mut World, text: impl Into<String>) {
        self.queue(world, UiAction::TypeText { text: text.into() });
    }

    pub fn press(&self, world: &mut World, key: impl Into<String>) {
        self.queue(world, UiAction::Press { key: key.into() });
    }

    pub fn scroll(&self, world: &mut World, dx: f32, dy: f32) {
        self.queue(world, UiAction::Scroll { dx, dy });
    }

    pub fn submit(&self, world: &mut World) {
        self.queue(world, UiAction::Submit);
    }

    pub fn wait_until(&self, world: &mut World, timeout_ms: u64) {
        self.queue(world, UiAction::WaitUntil { timeout_ms });
    }

    pub fn snapshot(&self, world: &mut World) -> Option<UiSnapshot> {
        build_snapshot(world, &self.selector)
    }

    fn queue(&self, world: &mut World, action: UiAction) {
        if self.selector.is_empty() {
            return;
        }
        let _ = world.write_message(UiActionRequest {
            selector: self.selector.clone(),
            action,
        });
    }
}

use crate::selector::UiSelector;
use bevy::prelude::*;

/// Semantic action requested against a [`UiSelector`](crate::UiSelector).
#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    Activate,
    Open,
    Close,
    Select { value: String },
    SetValue { value: String },
    TypeText { text: String },
    Press { key: String },
    Scroll { dx: f32, dy: f32 },
    Submit,
    WaitUntil { timeout_ms: u64 },
}

/// In-process action envelope consumed by [`UiAutomationPlugin`](crate::UiAutomationPlugin).
#[derive(Message, Debug, Clone, PartialEq)]
pub struct UiActionRequest {
    pub selector: UiSelector,
    pub action: UiAction,
}

impl UiActionRequest {
    pub fn new(selector: UiSelector, action: UiAction) -> Self {
        Self { selector, action }
    }
}

/// Observable outcome of applying one [`UiAction`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "automation", derive(serde::Serialize, serde::Deserialize))]
pub enum UiEffect {
    Activated,
    LinkActivated,
    Opened,
    Closed,
    Selected { value: String },
    ValueSet { value: String },
    TextTyped { value: String },
    Toggled { checked: bool },
    Submitted,
    Scrolled { dx: f32, dy: f32 },
    Ready,
    Disabled,
    Unsupported,
    Unresolved,
}

const MAX_JOURNAL_RECORDS: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct UiActionRecord {
    pub(crate) target: Option<Entity>,
    pub action: UiAction,
    pub effect: UiEffect,
}

/// Bounded history of applied actions, filtered per target by [`UiSnapshot`](crate::UiSnapshot).
#[derive(Resource, Debug, Default, Clone)]
pub struct UiActionJournal {
    records: Vec<UiActionRecord>,
}

impl UiActionJournal {
    pub fn records(&self) -> &[UiActionRecord] {
        &self.records
    }

    pub fn clear(&mut self) {
        self.records.clear();
    }

    pub(crate) fn record(&mut self, target: Option<Entity>, action: UiAction, effect: UiEffect) {
        if self.records.len() >= MAX_JOURNAL_RECORDS {
            self.records.remove(0);
        }
        self.records.push(UiActionRecord {
            target,
            action,
            effect,
        });
    }

    pub(crate) fn effects_for(&self, entity: Entity) -> Vec<UiEffect> {
        self.records
            .iter()
            .filter(|record| record.target == Some(entity))
            .map(|record| record.effect.clone())
            .collect()
    }
}

use crate::selector::UiSelector;
use beuvy_declarative::{DeclarativeNodeId, DeclarativeResolvedRef};
use beuvy_runtime::button::Button;
use beuvy_runtime::input::{InputField, InputType};
use beuvy_runtime::link::Link;
use beuvy_runtime::select::Select;
use bevy::prelude::*;

/// Optional automation tag for entities that have no declarative `ref`.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct UiTestId(pub String);

/// One addressable automation target. `entity` stays crate-private so callers
/// keep addressing targets through [`UiSelector`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiRefEntry {
    pub(crate) entity: Entity,
    pub ref_id: Option<String>,
    pub test_id: Option<String>,
    pub node_id: Option<String>,
    pub role: Option<String>,
    pub name: Option<String>,
}

/// Rebuilt resource index of resolvable targets, keyed by selector fields.
#[derive(Resource, Debug, Default, Clone)]
pub struct UiRefRegistry {
    entries: Vec<UiRefEntry>,
}

impl UiRefRegistry {
    pub fn entries(&self) -> &[UiRefEntry] {
        &self.entries
    }

    pub fn find(&self, selector: &UiSelector) -> Option<&UiRefEntry> {
        self.entries.iter().find(|entry| selector.matches(entry))
    }

    pub(crate) fn rebuild(&mut self, entries: Vec<UiRefEntry>) {
        self.entries = entries;
    }
}

pub(crate) fn refresh_ui_ref_registry(
    mut registry: ResMut<UiRefRegistry>,
    targets: Query<
        (
            Entity,
            Option<&DeclarativeResolvedRef>,
            Option<&UiTestId>,
            Option<&DeclarativeNodeId>,
            Option<&Button>,
            Option<&Select>,
            Option<&InputField>,
            Option<&Link>,
        ),
        Or<(With<DeclarativeResolvedRef>, With<UiTestId>)>,
    >,
) {
    let entries = targets
        .iter()
        .map(
            |(entity, resolved, test_id, node_id, button, select, input, link)| UiRefEntry {
                entity,
                ref_id: resolved.map(|value| value.0.clone()),
                test_id: test_id.map(|value| value.0.clone()),
                node_id: node_id.map(|value| value.0.clone()),
                role: role_of(button, select, input, link).map(str::to_string),
                name: name_of(button, select, input, link),
            },
        )
        .collect();
    registry.rebuild(entries);
}

fn role_of(
    button: Option<&Button>,
    select: Option<&Select>,
    input: Option<&InputField>,
    link: Option<&Link>,
) -> Option<&'static str> {
    if select.is_some() {
        return Some("select");
    }
    if let Some(input) = input {
        return Some(match input.input_type {
            InputType::Checkbox => "checkbox",
            InputType::Radio => "radio",
            InputType::Range => "slider",
            InputType::Text | InputType::Textarea | InputType::Number | InputType::Password => {
                "textbox"
            }
        });
    }
    if link.is_some() {
        return Some("link");
    }
    if button.is_some() {
        return Some("button");
    }
    None
}

fn name_of(
    button: Option<&Button>,
    select: Option<&Select>,
    input: Option<&InputField>,
    link: Option<&Link>,
) -> Option<String> {
    let name = select
        .map(|select| select.name.as_str())
        .or_else(|| input.map(|input| input.name.as_str()))
        .or_else(|| link.map(|link| link.name.as_str()))
        .or_else(|| button.map(|button| button.name.as_str()))?;
    (!name.is_empty()).then(|| name.to_string())
}

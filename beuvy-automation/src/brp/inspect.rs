use super::params::InspectParams;
use crate::registry::{UiRefEntry, UiRefRegistry};
use bevy::prelude::*;
use bevy_remote::builtin_methods::parse;
use bevy_remote::{BrpError, BrpResult};
use serde::Serialize;
use serde_json::{Value, json};

/// JSON view of one [`UiRefEntry`] that never exposes the backing [`Entity`].
#[derive(Serialize)]
struct TargetView<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    ref_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    test_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    node_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
}

impl<'a> From<&'a UiRefEntry> for TargetView<'a> {
    fn from(entry: &'a UiRefEntry) -> Self {
        Self {
            ref_id: entry.ref_id.as_deref(),
            test_id: entry.test_id.as_deref(),
            node_id: entry.node_id.as_deref(),
            role: entry.role.as_deref(),
            name: entry.name.as_deref(),
        }
    }
}

/// `beuvy/ui/inspect`: lists targets matching the optional selector filter.
pub(crate) fn inspect_handler(In(params): In<Option<Value>>, world: &World) -> BrpResult {
    let target = match params {
        Some(value) => parse::<InspectParams>(value)?.target,
        None => None,
    };
    let Some(registry) = world.get_resource::<UiRefRegistry>() else {
        return Err(BrpError::resource_not_present(
            "beuvy_automation::UiRefRegistry",
        ));
    };
    let targets = registry
        .entries()
        .iter()
        .filter(|entry| {
            target
                .as_ref()
                .is_none_or(|selector| selector.matches(entry))
        })
        .map(TargetView::from)
        .collect::<Vec<_>>();
    Ok(json!({ "targets": targets }))
}

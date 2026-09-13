use super::params::TargetParams;
use crate::snapshot::build_snapshot;
use bevy::prelude::*;
use bevy_remote::BrpResult;
use bevy_remote::builtin_methods::parse_some;
use serde_json::{Value, json};

/// `beuvy/ui/snapshot`: structured state for the resolved target, or `null`.
pub(crate) fn snapshot_handler(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let TargetParams { target } = parse_some(params)?;
    let snapshot = build_snapshot(world, &target);
    Ok(json!({ "snapshot": snapshot }))
}

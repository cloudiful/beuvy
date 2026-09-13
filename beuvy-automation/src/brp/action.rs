use super::params::{ActionParams, parse_action};
use crate::apply::apply_ui_action;
use bevy::prelude::*;
use bevy_remote::BrpResult;
use bevy_remote::builtin_methods::parse_some;
use serde_json::{Value, json};

/// `beuvy/ui/action`: applies one whitelisted semantic action synchronously and
/// reports the resulting [`UiEffect`](crate::UiEffect).
pub(crate) fn action_handler(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let ActionParams {
        target,
        action,
        value,
        dx,
        dy,
        timeout_ms,
    } = parse_some(params)?;
    let action = parse_action(&action, value, dx, dy, timeout_ms)?;
    let effect = apply_ui_action(world, &target, action);
    Ok(json!({ "target": target, "effect": effect }))
}

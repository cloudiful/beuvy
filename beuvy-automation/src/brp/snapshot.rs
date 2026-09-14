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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brp::plugin::BeuvyBrpPlugin;
    use crate::plugin::UiAutomationPlugin;
    use beuvy_declarative::DeclarativeResolvedRef;
    use beuvy_runtime::button::{Button, ButtonType};
    use bevy_remote::RemotePlugin;
    use serde_json::json;

    #[test]
    fn snapshot_json_carries_rotation_z_index_and_frames_elapsed() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAutomationPlugin)
            .add_plugins(RemotePlugin::default())
            .add_plugins(BeuvyBrpPlugin);
        app.world_mut().spawn((
            Button {
                name: "save".to_string(),
                button_type: ButtonType::Button,
            },
            DeclarativeResolvedRef("save".to_string()),
        ));
        app.update();

        let params =
            json!({ "target": { "test_id": null, "ref_id": "save", "role": null, "name": null } });
        let value = snapshot_handler(In(Some(params)), app.world_mut()).expect("snapshot");
        let snapshot = value.get("snapshot").expect("snapshot field");
        assert_eq!(snapshot["role"], "button");
        assert!(snapshot.get("rotation").is_some(), "snapshot={snapshot}");
        assert!(snapshot.get("z_index").is_some(), "snapshot={snapshot}");
        assert_eq!(
            snapshot.get("frames_elapsed").and_then(Value::as_u64),
            Some(1),
            "snapshot={snapshot}"
        );
    }
}

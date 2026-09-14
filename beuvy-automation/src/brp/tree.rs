use crate::registry::UiRefRegistry;
use crate::snapshot::build_snapshot_for_entry;
use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult};
use serde_json::{Value, json};

/// `beuvy/ui/tree`: one [`UiSnapshot`](crate::UiSnapshot) per registered
/// target, skipping entries no [`UiSelector`](crate::UiSelector) can address.
///
/// Each entry reuses the single-target snapshot core
/// ([`build_snapshot_for_entry`]), so `tree` and `snapshot` report identical
/// `role`/`visible`/`enabled`/`focused`/`open`/`value`/`bounds`/`rotation`/
/// `z_index`/`frames_elapsed` shapes. The only deliberate difference is the
/// echoed `target`: a row carries the entry's full-identity selector (every
/// known selector field), while `snapshot` echoes the caller's query selector. The response mirrors the existing
/// `{"targets": ...}` / `{"snapshot": ...}` style:
///
/// ```json
/// { "snapshots": [ { "target": ..., "role": "button", "...": null } ], "skipped": 0 }
/// ```
///
/// Counting rule: `snapshots.len() + skipped` always equals the registry size.
/// `skipped` counts entries whose only identity is a declarative `node_id`
/// (unaddressable through [`UiSelector`](crate::UiSelector)); with the current
/// registry query every entry carries a `ref_id` or `test_id`, so `skipped` is
/// `0` and is reported explicitly to distinguish "empty tree" from lossy
/// export. Unresolvable targets are skipped, never fabricated.
///
/// Read-only: entries never expose the backing [`Entity`](bevy::ecs::entity::Entity).
/// Settle semantics match `snapshot`: `frames_elapsed == 0` means `bounds` may
/// be zero/`null`; a zero-sized node is indistinguishable from a not-yet-laid-out
/// one, so callers wait ≥1–2 frames (or use `WaitUntil`) instead of guessing.
pub(crate) fn tree_handler(In(_params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let entries = {
        let Some(registry) = world.get_resource::<UiRefRegistry>() else {
            return Err(BrpError::resource_not_present(
                "beuvy_automation::UiRefRegistry",
            ));
        };
        registry.entries().to_vec()
    };
    let mut snapshots = Vec::with_capacity(entries.len());
    let mut skipped = 0usize;
    for entry in &entries {
        match build_snapshot_for_entry(world, entry) {
            Some(snapshot) => snapshots.push(snapshot),
            None => skipped += 1,
        }
    }
    Ok(json!({ "snapshots": snapshots, "skipped": skipped }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brp::plugin::BeuvyBrpPlugin;
    use crate::plugin::UiAutomationPlugin;
    use beuvy_declarative::DeclarativeResolvedRef;
    use beuvy_runtime::button::{Button, ButtonType};
    use bevy::ui::ZIndex;
    use bevy_remote::RemotePlugin;

    fn tree_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAutomationPlugin)
            .add_plugins(RemotePlugin::default())
            .add_plugins(BeuvyBrpPlugin);
        app
    }

    fn spawn_button(world: &mut World, ref_id: &str) -> Entity {
        world
            .spawn((
                Button {
                    name: ref_id.to_string(),
                    button_type: ButtonType::Button,
                },
                DeclarativeResolvedRef(ref_id.to_string()),
            ))
            .id()
    }

    #[test]
    fn tree_returns_every_target_with_new_fields() {
        let mut app = tree_app();
        spawn_button(app.world_mut(), "save");
        let language = spawn_button(app.world_mut(), "language");
        app.world_mut().entity_mut(language).insert(ZIndex(2));
        app.update();
        app.update();

        let value = tree_handler(In(None), app.world_mut()).expect("tree");
        let snapshots = value
            .get("snapshots")
            .and_then(Value::as_array)
            .expect("snapshots array");
        assert_eq!(snapshots.len(), 2);
        assert_eq!(value.get("skipped").and_then(Value::as_u64), Some(0));
        for entry in snapshots {
            assert!(entry.get("rotation").is_some(), "entry={entry}");
            assert!(entry.get("z_index").is_some(), "entry={entry}");
            assert_eq!(
                entry.get("frames_elapsed").and_then(Value::as_u64),
                Some(2),
                "entry={entry}"
            );
        }
        let language = snapshots
            .iter()
            .find(|entry| entry["target"]["ref_id"] == "language")
            .expect("language entry");
        assert_eq!(language["role"], "button");
        assert_eq!(language["z_index"], 2);
        assert_eq!(language["bounds"], Value::Null);
    }
}

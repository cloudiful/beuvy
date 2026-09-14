use super::action::action_handler;
use super::inspect::inspect_handler;
use super::snapshot::snapshot_handler;
use super::tree::tree_handler;
use super::{
    EXTRAS_SCREENSHOT_METHOD, UI_ACTION_METHOD, UI_INSPECT_METHOD, UI_SCREENSHOT_METHOD,
    UI_SNAPSHOT_METHOD, UI_TREE_METHOD,
};
use bevy::prelude::*;
use bevy_remote::{RemoteMethodSystemId, RemoteMethods, RemotePlugin};

/// Built-in BRP verbs that write arbitrary ECS state.
///
/// They are removed from [`RemoteMethods`] so the remote surface stays
/// read-only plus whitelisted [`UiAction`](crate::UiAction) writes; in
/// particular `world.mutate_components` must never be reachable.
const DENIED_BUILTIN_METHODS: &[&str] = &[
    "world.spawn_entity",
    "world.insert_components",
    "world.remove_components",
    "world.despawn_entity",
    "world.reparent_entities",
    "world.mutate_components",
    "world.insert_resources",
    "world.remove_resources",
    "world.mutate_resources",
    "world.trigger_event",
    "world.write_message",
];

/// Registers the `beuvy/ui/*` semantic methods and restricts the built-in set.
///
/// Add this after [`RemotePlugin`] and, when used, after
/// [`BrpExtrasPlugin`](bevy_brp_extras::BrpExtrasPlugin) so the screenshot
/// alias can pick up the extras verb. If [`RemotePlugin`] is missing this
/// plugin adds the default one first.
pub struct BeuvyBrpPlugin;

impl Plugin for BeuvyBrpPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<RemotePlugin>() {
            app.add_plugins(RemotePlugin::default());
        }
        let world = app.world_mut();
        register_beuvy_methods(world);
        restrict_builtin_methods(world);
        alias_extras_screenshot(world);
    }
}

fn register_beuvy_methods(world: &mut World) {
    let methods = [
        (
            UI_INSPECT_METHOD,
            RemoteMethodSystemId::Instant(world.register_system(inspect_handler)),
        ),
        (
            UI_ACTION_METHOD,
            RemoteMethodSystemId::Instant(world.register_system(action_handler)),
        ),
        (
            UI_SNAPSHOT_METHOD,
            RemoteMethodSystemId::Instant(world.register_system(snapshot_handler)),
        ),
        (
            UI_TREE_METHOD,
            RemoteMethodSystemId::Instant(world.register_system(tree_handler)),
        ),
    ];
    let mut remote_methods = world.resource_mut::<RemoteMethods>();
    for (name, system_id) in methods {
        remote_methods.insert(name, system_id);
    }
}

fn restrict_builtin_methods(world: &mut World) {
    let filtered = {
        let methods = world.resource::<RemoteMethods>();
        let mut filtered = RemoteMethods::new();
        for name in methods.methods() {
            if DENIED_BUILTIN_METHODS.contains(&name.as_str()) {
                continue;
            }
            if let Some(system_id) = methods.get(&name).copied() {
                filtered.insert(name, system_id);
            }
        }
        filtered
    };
    *world.resource_mut::<RemoteMethods>() = filtered;
}

fn alias_extras_screenshot(world: &mut World) {
    let mut methods = world.resource_mut::<RemoteMethods>();
    if let Some(system_id) = methods.get(EXTRAS_SCREENSHOT_METHOD).copied() {
        methods.insert(UI_SCREENSHOT_METHOD, system_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::UiAutomationPlugin;

    fn automation_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAutomationPlugin)
            .add_plugins(RemotePlugin::default())
            .add_plugins(BeuvyBrpPlugin);
        app
    }

    #[test]
    fn registers_semantic_methods_and_denies_component_writes() {
        let mut app = automation_app();
        let methods = app.world_mut().resource_mut::<RemoteMethods>().methods();
        assert!(methods.iter().any(|name| name == UI_INSPECT_METHOD));
        assert!(methods.iter().any(|name| name == UI_ACTION_METHOD));
        assert!(methods.iter().any(|name| name == UI_SNAPSHOT_METHOD));
        assert!(methods.iter().any(|name| name == UI_TREE_METHOD));
        assert!(methods.iter().any(|name| name == "world.get_components"));
        assert!(!methods.iter().any(|name| name == "world.mutate_components"));
        assert!(!methods.iter().any(|name| name == "world.insert_components"));
        assert!(!methods.iter().any(|name| name == "world.write_message"));
    }

    #[test]
    fn aliases_extras_screenshot_when_extras_are_present() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAutomationPlugin)
            .add_plugins(RemotePlugin::default())
            .add_plugins(bevy_brp_extras::BrpExtrasPlugin)
            .add_plugins(BeuvyBrpPlugin);
        let methods = app.world_mut().resource_mut::<RemoteMethods>().methods();
        assert!(methods.iter().any(|name| name == EXTRAS_SCREENSHOT_METHOD));
        assert!(methods.iter().any(|name| name == UI_SCREENSHOT_METHOD));
    }
}

use crate::action::{UiActionJournal, UiActionRequest};
use crate::apply::apply_ui_action_requests;
use crate::registry::{UiRefRegistry, refresh_ui_ref_registry};
use beuvy_runtime::button::ButtonClickMessage;
use beuvy_runtime::input::{InputSubmitMessage, InputValueChangedMessage};
use beuvy_runtime::link::LinkActivatedMessage;
use beuvy_runtime::select::SelectValueChangedMessage;
use bevy::prelude::*;

/// Installs the in-process automation pipeline: message registration, the ref
/// registry, the action journal, the frame counter, and registry-refresh plus
/// action-apply systems.
pub struct UiAutomationPlugin;

/// Frames elapsed since [`UiAutomationPlugin`] started.
///
/// Incremented once per frame in the `Last` schedule at negligible cost.
/// Snapshots expose it read-only as a settle hint (`0` means layout has likely
/// not run yet); it never drives actions.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UiFrameCounter(pub u64);

impl Plugin for UiAutomationPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<UiActionRequest>()
            .add_message::<ButtonClickMessage>()
            .add_message::<LinkActivatedMessage>()
            .add_message::<SelectValueChangedMessage>()
            .add_message::<InputValueChangedMessage>()
            .add_message::<InputSubmitMessage>()
            .init_resource::<UiRefRegistry>()
            .init_resource::<UiActionJournal>()
            .init_resource::<UiFrameCounter>()
            .add_systems(
                Update,
                (refresh_ui_ref_registry, apply_ui_action_requests).chain(),
            )
            .add_systems(Last, tick_ui_frame_counter);
    }
}

fn tick_ui_frame_counter(mut counter: ResMut<UiFrameCounter>) {
    counter.0 = counter.0.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_counter_increments_once_per_update() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAutomationPlugin);
        app.update();
        app.update();
        app.update();
        assert_eq!(app.world().resource::<UiFrameCounter>().0, 3);
    }
}

use crate::action::{UiActionJournal, UiActionRequest};
use crate::apply::apply_ui_action_requests;
use crate::registry::{UiRefRegistry, refresh_ui_ref_registry};
use beuvy_runtime::button::ButtonClickMessage;
use beuvy_runtime::input::{InputSubmitMessage, InputValueChangedMessage};
use beuvy_runtime::link::LinkActivatedMessage;
use beuvy_runtime::select::SelectValueChangedMessage;
use bevy::prelude::*;

/// Installs the in-process automation pipeline: message registration, the ref
/// registry, the action journal, and registry-refresh plus action-apply systems.
pub struct UiAutomationPlugin;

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
            .add_systems(
                Update,
                (refresh_ui_ref_registry, apply_ui_action_requests).chain(),
            );
    }
}

mod build;
mod model;
mod systems;

pub use self::replace_select_options as replace_select_options_public;
pub use model::{
    AddSelect, AddSelectOption, Select, SelectOptionState, SelectPanel, SelectValueChangedMessage,
    default_select_node, selected_option, sync_select_label, trigger_label_entity,
};

pub fn replace_select_options(
    commands: &mut Commands,
    select_entity: Entity,
    select: &mut Select,
    options: impl IntoIterator<Item = AddSelectOption>,
) {
    let options = options.into_iter().collect::<Vec<_>>();
    let mut cloned = select.clone();
    commands.queue(move |world: &mut World| {
        build::rebuild_select_options_runtime(world, select_entity, &mut cloned, options);
    });
}

use crate::button::ButtonSet;
use crate::form_item::FormItemSet;
use bevy::prelude::*;
use build::add_select;
use systems::{
    close_selects_on_foreign_click, handle_select_clicks, sync_select_accessory_layout,
    sync_select_button_layouts, sync_select_option_indicators, sync_select_semantics,
    sync_select_visual_state,
};

pub struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::popup::PopupPlugin>() {
            app.add_plugins(crate::popup::PopupPlugin);
        }
        app.add_message::<PointerClick>()
            .add_message::<crate::button::ButtonClickMessage>()
            .add_message::<SelectValueChangedMessage>()
            .add_systems(Update, add_select.after(FormItemSet::Build))
            .add_systems(
                Update,
                (
                    close_selects_on_foreign_click,
                    handle_select_clicks.after(close_selects_on_foreign_click),
                    sync_select_visual_state.after(handle_select_clicks),
                    sync_select_semantics.after(handle_select_clicks),
                    sync_select_button_layouts,
                    sync_select_accessory_layout,
                    sync_select_option_indicators,
                )
                    .after(ButtonSet::Build),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::popup::PopupPlugin;

    #[test]
    fn select_plugin_schedule_initializes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(SelectPlugin);
        app.update();
    }

    #[test]
    fn select_plugin_registers_popup_placement() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(SelectPlugin);
        assert!(
            app.is_plugin_added::<PopupPlugin>(),
            "SelectPlugin alone must provide popup placement"
        );
        app.update();
    }

    #[test]
    fn uikit_plugin_registers_popup_once() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::UiKitPlugin);
        assert!(
            app.is_plugin_added::<PopupPlugin>(),
            "UiKitPlugin must provide popup placement"
        );
        assert!(
            app.is_plugin_added::<SelectPlugin>(),
            "UiKitPlugin must provide select behavior"
        );
        // UiKitPlugin needs assets/window at run time, so only verify
        // registration here; behavior is covered by popup/select tests.
    }
}

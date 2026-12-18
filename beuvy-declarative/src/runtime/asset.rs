use super::semantic::{
    handle_form_button_clicks, handle_form_input_submits, handle_label_clicks,
    sync_fieldset_disabled_states,
};
use super::state::{
    DeclarativeActionMessage, DeclarativeDependencyIndex, DeclarativeDirtyBindings,
    DeclarativeFormResetMessage, DeclarativeFormSubmitMessage,
};
use super::state::{DeclarativeRefRects, DeclarativeUiRuntimeValues};
use super::sync::{
    apply_declarative_local_state_assignments, clear_declarative_binding_changes,
    collect_declarative_dirty_bindings, dispatch_activate_actions, dispatch_input_actions,
    dispatch_scroll_actions, dispatch_select_change_actions, dispatch_submit_reset_actions,
    dispatch_wheel_actions, handle_declarative_label_click, index_class_binding_dependencies,
    index_disabled_binding_dependencies, index_field_value_binding_dependencies,
    index_image_binding_dependencies, index_link_binding_dependencies,
    index_ref_binding_dependencies, index_select_binding_dependencies,
    index_style_binding_dependencies, index_text_binding_dependencies,
    index_visibility_binding_dependencies, infer_wrapped_label_targets,
    materialize_declarative_refs, sync_declarative_button_text_bindings,
    sync_declarative_class_bindings, sync_declarative_disabled, sync_declarative_disabled_inputs,
    sync_declarative_disabled_selects, sync_declarative_field_values,
    sync_declarative_image_bindings, sync_declarative_link_bindings,
    sync_declarative_link_text_bindings, sync_declarative_node_style_bindings,
    sync_declarative_picker_disabled, sync_declarative_ref_rects, sync_declarative_select_bindings,
    sync_declarative_text_bindings, sync_declarative_visibility,
    write_date_picker_values_to_runtime_store, write_input_values_to_runtime_store,
    write_select_values_to_runtime_store, write_time_picker_values_to_runtime_store,
};
use crate::ast::DeclarativeUiAsset;
use crate::style::{BeuvyStyleSource, replace_style_source};
use bevy::prelude::*;
#[cfg(any(feature = "vue", feature = "react"))]
use {
    crate::error::DeclarativeUiAssetLoadError,
    bevy::asset::{AssetLoader, LoadContext, io::Reader},
    bevy::reflect::TypePath,
};

#[cfg(any(feature = "vue", feature = "react"))]
macro_rules! ui_loader {
    ($loader:ident, $extension:literal, $parse:path) => {
        #[derive(Default, TypePath)]
        pub struct $loader(crate::NativeRegistry);

        impl AssetLoader for $loader {
            type Asset = DeclarativeUiAsset;
            type Settings = ();
            type Error = DeclarativeUiAssetLoadError;

            async fn load(
                &self,
                reader: &mut dyn Reader,
                _settings: &Self::Settings,
                load_context: &mut LoadContext<'_>,
            ) -> Result<Self::Asset, Self::Error> {
                let mut bytes = Vec::new();
                reader.read_to_end(&mut bytes).await?;
                let raw = std::str::from_utf8(&bytes)
                    .map_err(|error| DeclarativeUiAssetLoadError::InvalidUtf8(error.to_string()))?;
                $parse(raw, load_context, &self.0).await
            }

            fn extensions(&self) -> &[&str] {
                &[$extension]
            }
        }
    };
}

#[cfg(feature = "vue")]
async fn load_vue(
    raw: &str,
    _: &mut LoadContext<'_>,
    registry: &crate::NativeRegistry,
) -> Result<DeclarativeUiAsset, DeclarativeUiAssetLoadError> {
    registry.parse_vue(raw)
}

#[cfg(feature = "vue")]
ui_loader!(DeclarativeUiAssetLoader, "vue", load_vue);
#[cfg(feature = "react")]
ui_loader!(ReactUiAssetLoader, "tsx", crate::parser::load_tsx);

#[derive(Debug, Clone, Default)]
pub struct DeclarativeUiPlugin {
    style_source: Option<BeuvyStyleSource>,
}

impl DeclarativeUiPlugin {
    pub fn with_style_source(style_source: BeuvyStyleSource) -> Self {
        Self {
            style_source: Some(style_source),
        }
    }
}

impl Plugin for DeclarativeUiPlugin {
    fn build(&self, app: &mut App) {
        if let Some(style_source) = &self.style_source {
            app.insert_resource(style_source.clone());
        } else {
            app.init_resource::<BeuvyStyleSource>();
        }
        let style_source = app.world().resource::<BeuvyStyleSource>().clone();
        replace_style_source(style_source);
        crate::interaction::install(app);
        crate::drag::install(app);
        crate::transition::install(app);
        crate::controls::install(app);
        crate::floating::install(app);
        if !app.is_plugin_added::<crate::ProgressPlugin>() {
            app.add_plugins(crate::ProgressPlugin);
        }
        app.init_asset::<DeclarativeUiAsset>()
            .init_resource::<crate::NativeRegistry>();
        #[cfg(feature = "vue")]
        app.register_asset_loader(DeclarativeUiAssetLoader(
            app.world().resource::<crate::NativeRegistry>().clone(),
        ));
        #[cfg(feature = "react")]
        app.register_asset_loader(ReactUiAssetLoader(
            app.world().resource::<crate::NativeRegistry>().clone(),
        ));
        app.init_resource::<DeclarativeUiRuntimeValues>()
            .init_resource::<DeclarativeRefRects>()
            .init_resource::<DeclarativeDependencyIndex>()
            .init_resource::<DeclarativeDirtyBindings>()
            .add_message::<crate::NativeUiEvent>()
            .add_message::<DeclarativeActionMessage>()
            .add_message::<DeclarativeFormSubmitMessage>()
            .add_message::<DeclarativeFormResetMessage>()
            .add_observer(dispatch_wheel_actions)
            .add_systems(
                PreUpdate,
                (
                    super::live::sync_live_ui,
                    super::keyed::sync_keyed_lists,
                    super::virtual_view::sync,
                )
                    .chain(),
            )
            .add_systems(Last, DeclarativeDependencyIndex::prune_despawned)
            .add_systems(
                Update,
                (
                    write_input_values_to_runtime_store,
                    write_select_values_to_runtime_store.after(write_input_values_to_runtime_store),
                    write_date_picker_values_to_runtime_store
                        .after(write_select_values_to_runtime_store),
                    write_time_picker_values_to_runtime_store
                        .after(write_date_picker_values_to_runtime_store),
                    infer_wrapped_label_targets.after(write_time_picker_values_to_runtime_store),
                    handle_declarative_label_click.after(infer_wrapped_label_targets),
                    apply_declarative_local_state_assignments.after(handle_declarative_label_click),
                    materialize_declarative_refs.after(apply_declarative_local_state_assignments),
                    sync_declarative_ref_rects.after(materialize_declarative_refs),
                ),
            )
            .add_systems(
                Update,
                (
                    index_text_binding_dependencies.after(sync_declarative_ref_rects),
                    index_select_binding_dependencies.after(index_text_binding_dependencies),
                    index_visibility_binding_dependencies.after(index_select_binding_dependencies),
                    index_disabled_binding_dependencies
                        .after(index_visibility_binding_dependencies),
                    index_style_binding_dependencies.after(index_disabled_binding_dependencies),
                    index_class_binding_dependencies.after(index_style_binding_dependencies),
                    index_field_value_binding_dependencies.after(index_class_binding_dependencies),
                    index_image_binding_dependencies.after(index_field_value_binding_dependencies),
                    index_link_binding_dependencies.after(index_image_binding_dependencies),
                    index_ref_binding_dependencies.after(index_link_binding_dependencies),
                    super::sync::index_native_bindings.after(index_ref_binding_dependencies),
                    collect_declarative_dirty_bindings.after(super::sync::index_native_bindings),
                    super::sync::sync_native_bindings
                        .in_set(crate::NativeUiSet::SyncProps)
                        .after(collect_declarative_dirty_bindings)
                        .before(clear_declarative_binding_changes),
                ),
            )
            .add_systems(
                Update,
                (
                    sync_beuvy_style_source.after(collect_declarative_dirty_bindings),
                    sync_fieldset_disabled_states.after(sync_beuvy_style_source),
                    sync_declarative_visibility.after(sync_fieldset_disabled_states),
                    sync_declarative_text_bindings
                        .after(sync_declarative_visibility)
                        .after(beuvy_runtime::text::TextBuild),
                    sync_declarative_button_text_bindings.after(sync_declarative_text_bindings),
                    sync_declarative_link_text_bindings
                        .after(sync_declarative_button_text_bindings),
                    sync_declarative_select_bindings.after(sync_declarative_link_text_bindings),
                    sync_declarative_disabled.after(sync_declarative_select_bindings),
                    sync_declarative_disabled_inputs.after(sync_declarative_disabled),
                    sync_declarative_disabled_selects.after(sync_declarative_disabled_inputs),
                    sync_declarative_picker_disabled.after(sync_declarative_disabled_selects),
                    sync_declarative_field_values.after(sync_declarative_picker_disabled),
                    sync_declarative_image_bindings.after(sync_declarative_field_values),
                    sync_declarative_link_bindings.after(sync_declarative_image_bindings),
                    sync_declarative_class_bindings.after(sync_declarative_link_bindings),
                    sync_declarative_node_style_bindings.after(sync_declarative_class_bindings),
                ),
            )
            .add_systems(
                Update,
                (
                    handle_label_clicks.after(sync_declarative_node_style_bindings),
                    handle_form_button_clicks.after(handle_label_clicks),
                    handle_form_input_submits.after(handle_form_button_clicks),
                    super::sync::dispatch_native_actions
                        .in_set(crate::NativeUiSet::DispatchEvents)
                        .after(crate::NativeUiSet::SyncProps)
                        .before(clear_declarative_binding_changes),
                    dispatch_activate_actions.after(handle_form_input_submits),
                    dispatch_input_actions.after(dispatch_activate_actions),
                    dispatch_select_change_actions.after(dispatch_input_actions),
                    dispatch_scroll_actions.after(dispatch_select_change_actions),
                    dispatch_submit_reset_actions.after(dispatch_scroll_actions),
                    clear_declarative_binding_changes.after(dispatch_submit_reset_actions),
                ),
            );
    }
}

fn sync_beuvy_style_source(source: Res<BeuvyStyleSource>) {
    if source.is_changed() {
        replace_style_source(source.clone());
    }
}

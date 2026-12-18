#![doc = r#"
`beuvy-declarative` is the declarative (Vue-style) UI authoring layer for Beuvy.

It parses `.vue`-style templates into assets and materializes them on top of
[`beuvy-runtime`], including refs, bindings, conditional subtrees, and the
shell loader. The `beuvy` facade crate re-exports this surface so external
`use beuvy::DeclarativeX` call sites keep working unchanged.
"#]
// These lints are inherited verbatim from the former root `beuvy` declarative
// modules; the extraction is a mechanical move and must not refactor them.
#![allow(
    clippy::clone_on_copy,
    clippy::collapsible_if,
    clippy::derivable_impls,
    clippy::field_reassign_with_default,
    clippy::items_after_test_module,
    clippy::needless_option_as_deref,
    clippy::too_many_arguments,
    clippy::type_complexity
)]

mod actions;
mod ast;
#[cfg(any(feature = "vue", feature = "react", test))]
mod basic;
mod controls;
mod drag;
mod error;
mod floating;
mod transition;
pub use beuvy_components::{controls::*, floating::*};
mod native;
pub use beuvy_components::{
    Progress, ProgressPlugin, ProgressTone, VirtualGrid, VirtualList, VirtualWindow,
};
pub use beuvy_schema::{NativeComponentSpec, NativeProp, NativePropKind};
pub use native::*;
mod interaction;
#[cfg(any(feature = "vue", feature = "react", test))]
mod parser;
mod runtime;
mod style;
mod value;

pub use actions::{DeclarativeActionSpec, resolve_action_spec, set_action_resolver};
pub use ast::{
    DeclarativeAlignContent, DeclarativeAlignItems, DeclarativeAlignSelf, DeclarativeBorderRadius,
    DeclarativeButtonType, DeclarativeClassBinding, DeclarativeComputedLocal,
    DeclarativeConditionExpr, DeclarativeConditional, DeclarativeContainerKind, DeclarativeDisplay,
    DeclarativeEventBinding, DeclarativeEventKind, DeclarativeFlexDirection, DeclarativeFlexWrap,
    DeclarativeForEach, DeclarativeJustifyContent, DeclarativeLiteral, DeclarativeLocalizedTextArg,
    DeclarativeNodeStyle, DeclarativeNodeStyleBinding, DeclarativeNumber, DeclarativeOnClick,
    DeclarativeOverflowAxis, DeclarativePositionType, DeclarativeRefSource, DeclarativeRuntimeExpr,
    DeclarativeScriptType, DeclarativeSelectOption, DeclarativeStateAssignment,
    DeclarativeStateVisualStyles, DeclarativeTextKeySource, DeclarativeTextKind,
    DeclarativeTextStyle, DeclarativeTransitionProperty, DeclarativeTransitionTiming,
    DeclarativeTypographyStyle, DeclarativeUiAsset, DeclarativeUiNode, DeclarativeUiRect,
    DeclarativeUiTextContent, DeclarativeUiTextSegment, DeclarativeVal, DeclarativeValueExpr,
    DeclarativeVisualStyle,
};
pub use beuvy_components::{
    AddDatePicker, AddTimePicker, DatePicker, DatePickerValueChangedMessage, DateRange, DateValue,
    PickerPlugin, TimePicker, TimePickerValueChangedMessage, TimeRange, TimeStep, TimeValue,
};
pub use beuvy_components::{DatePickerPlugin, TimePickerPlugin};
pub use error::DeclarativeUiAssetLoadError;
#[cfg(any(feature = "vue", test))]
pub use parser::parse_declarative_ui_asset;
#[cfg(feature = "react")]
pub use parser::parse_react_ui_asset;
#[cfg(feature = "vue")]
pub use runtime::DeclarativeUiAssetLoader;
#[cfg(feature = "react")]
pub use runtime::ReactUiAssetLoader;
pub use runtime::{
    DeclarativeActionMessage, DeclarativeAppliedTemplateHotReload, DeclarativeBindingDeps,
    DeclarativeBindingKind, DeclarativeCheckedBinding, DeclarativeClassBindingObserverState,
    DeclarativeClassBindings, DeclarativeConditionalChainState, DeclarativeConditionalSubtree,
    DeclarativeContainerSemantic, DeclarativeDependencyIndex, DeclarativeDirtyBindings,
    DeclarativeDisabledExpr, DeclarativeEventBindings, DeclarativeEventData,
    DeclarativeExplicitDisabled, DeclarativeFieldsetState, DeclarativeFormResetMessage,
    DeclarativeFormSubmitMessage, DeclarativeImageBindingState, DeclarativeLabelForTarget,
    DeclarativeLabelNode, DeclarativeLinkBindingState, DeclarativeLocalState,
    DeclarativeModelBinding, DeclarativeNodeId, DeclarativeNodeStyleBindingComponent,
    DeclarativeNodeStyleBindingState, DeclarativeOnClickAssignment, DeclarativeRefBinding,
    DeclarativeRefRects, DeclarativeResolvedRef, DeclarativeResolvedSelectOption,
    DeclarativeResolvedText, DeclarativeRootComputedLocals, DeclarativeRootUiAsset,
    DeclarativeRootViewModel, DeclarativeSelectBindingState, DeclarativeShowExpr,
    DeclarativeTextBinding, DeclarativeUiBuildContext, DeclarativeUiPlugin,
    DeclarativeUiRuntimeValues, DeclarativeUiSlot, DeclarativeUiSlots, DeclarativeValueBinding,
    LiveUi, ResolvedDeclarativeEventBinding, apply_node_style, direct_conditional_chain_states,
    load_internal_declarative_ui_shell, materialize_declarative_ui_shell_on_entity_in_world,
    materialize_internal_declarative_ui_shell_on_entity_in_world, parse_hex_color,
    rematerialize_declarative_container_children_in_world, resolve_path, resolve_runtime_path,
    runtime_visual_styles, set_ref_resolver, spawn_declarative_ui_tree_collect_slots,
    spawn_declarative_ui_tree_collect_slots_in_world,
};
pub use style::{BeuvyStyleSource, replace_style_source};
pub use value::UiValue;

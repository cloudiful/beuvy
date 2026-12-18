#![doc = r#"
`beuvy` is the facade crate for the Beuvy UI stack.

By default it exposes both layers:

- the reusable runtime controls and style system from [`beuvy-runtime`]
- the declarative authoring layer from [`beuvy-declarative`], which parses and
  materializes UI assets on top of that runtime

Feature flags:

- `runtime` (default): re-export the low-level Bevy UI kit from
  [`beuvy-runtime`]
- `declarative` (default): re-export the parser, asset loader, bindings, and
  shell materialization APIs from [`beuvy-declarative`]
- `vue`: current alias for the high-level declarative authoring layer; reserved
  for future Vue-flavored surface expansion
"#]

#[cfg(feature = "runtime")]
pub use beuvy_runtime::{
    AddButton, AddInput, AddSelect, AddSelectOption, AddText, ButtonType, InputRuntimeValue,
    InputSubmitMessage, MouseWheelScroll, RuntimeStyleSource, Select, SelectPanel,
    SelectValueChangedMessage, StyleSheetError, UiKitPlugin, UiStyleSheet, button,
    compose_style_sheet, default_select_node, default_style_sheet,
    drag::*,
    focus::{UiFocusable, UiFocused},
    input, interaction_style as state_style,
    navigation::{DefaultFocus, FocusScope, NavigationActivate, NavigationPlugin},
    overlay::{
        Overlay, OverlayDismiss, OverlayDismissReason, OverlayPlugin, OverlaySet, OverlayStack,
    },
    parse_style_classes_with_sheet, parse_style_sheet, parse_utility_classes,
    replace_runtime_style_source, runtime_style_sheet, runtime_style_source, scroll,
    scroll_container_node, select, selected_option, stylesheet, stylesheet_font_size_for_tag,
    sync_select_label, text,
    text::FontResource,
    theme::{ComponentSize, ComponentStyle, ComponentTheme},
    transition::*,
    trigger_label_entity, utility,
};

#[cfg(feature = "declarative-core")]
pub use beuvy_declarative::*;

#[cfg(feature = "game-ui")]
pub use beuvy_game_ui as game_ui;

/// Semantic UI automation plus the optional BRP/HTTP debug transport.
#[cfg(feature = "automation")]
pub use beuvy_automation as automation;

use crate::actions::resolve_action_spec;
use crate::ast::*;
use crate::basic::button::parse_declarative_button_node;
use crate::basic::container::parse_declarative_container_node;
use crate::basic::input::parse_declarative_input_node;
use crate::basic::select::parse_declarative_select_node;
use crate::basic::text::parse_declarative_text_node;
use crate::error::DeclarativeUiAssetLoadError;
use beuvy_runtime::utility::{
    UtilityAlignContent, UtilityAlignItems, UtilityAlignSelf, UtilityDisplay, UtilityFlexDirection,
    UtilityFlexWrap, UtilityJustifyContent, UtilityOverflowAxis, UtilityPositionType,
    UtilityStylePatch, UtilityTransitionProperty, UtilityTransitionTiming, UtilityVal,
    UtilityVisualStylePatch,
};
use std::collections::BTreeMap;

mod action;
mod attr;
mod condition;
#[cfg(any(feature = "vue", test))]
mod entry;
mod native;
mod node;
mod onclick;
#[cfg(feature = "react")]
mod react;
mod repeat;
mod runtime_expr;
#[cfg(any(feature = "vue", test))]
mod script;
mod source;
mod style;
mod style_binding;

pub(crate) use source::SourceNode;

pub(crate) use attr::{
    attr, attr_error, bound_attr, dsl_error, element_children, model_attr, parse_binding_path_expr,
    parse_bool_or_condition_attr, parse_event_bindings, parse_mustache_expr, parse_ref_binding,
    parse_show_attr, parse_usize, reject_hidden_attrs, reject_legacy_attrs,
    reject_legacy_bind_attrs, reject_legacy_event_attrs, reject_style_attrs,
    reject_style_attrs_except, required_attr,
};
pub(crate) use condition::{parse_condition_expr, parse_conditional};
#[cfg(any(feature = "vue", test))]
pub use entry::parse_declarative_ui_asset;
pub(crate) use node::{parse_child_nodes, parse_text_content};
pub(crate) use onclick::parse_onclick;
#[cfg(feature = "react")]
pub(crate) use react::load_tsx;
#[cfg(feature = "react")]
pub use react::parse_react_ui_asset;
pub(crate) use style::{
    font_family_role_from_utility, font_style_from_utility, text_transform_from_utility,
};
#[allow(unused_imports)]
pub(crate) use style::{parse_class_bindings, parse_utility_class_patch};
pub(crate) use style::{parse_node_style, parse_state_visual_styles, parse_visual_style};
pub(crate) use style_binding::parse_node_style_binding;

use action::parse_literal;
use condition::validate_conditional_chain;
use node::{default_text_size_for_tag, parse_node};
pub(crate) use repeat::parse_v_for;
pub(crate) use runtime_expr::parse_runtime_expr;
#[cfg(any(feature = "vue", test))]
use script::{parse_root_script, parse_script_source};
pub(crate) use style::parse_text_style;

#[derive(Debug, Clone, Default, PartialEq)]
struct DeclarativeRootScript {
    state: Vec<DeclarativeStateAssignment>,
    computed: Vec<DeclarativeComputedLocal>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DeclarativeStateSpec {
    pub(crate) mutable: bool,
    pub(crate) type_hint: DeclarativeScriptType,
}

fn build_asset(
    root: SourceNode<'_>,
    script: DeclarativeRootScript,
) -> Result<DeclarativeUiAsset, DeclarativeUiAssetLoadError> {
    let specs = script
        .state
        .iter()
        .map(|state| {
            (
                state.name.clone(),
                DeclarativeStateSpec {
                    mutable: state.mutable,
                    type_hint: state.type_hint,
                },
            )
        })
        .collect();
    let mut root = parse_node(root, &specs)?;
    assign_node_ids(&mut root, "0");
    Ok(DeclarativeUiAsset {
        root_state: script.state,
        root_computed: script.computed,
        root,
    })
}

fn assign_node_ids(node: &mut DeclarativeUiNode, path: &str) {
    node.set_node_id(path.to_string());
    if let Some(children) = node.children_mut() {
        for (index, child) in children.iter_mut().enumerate() {
            assign_node_ids(child, &format!("{path}.{index}"));
        }
    }
}

fn parse_state_name(
    node: SourceNode<'_>,
    attr_name: &str,
    raw: &str,
) -> Result<String, DeclarativeUiAssetLoadError> {
    if is_identifier(raw) {
        Ok(raw.to_string())
    } else {
        Err(attr_error(node, attr_name, raw, "expected identifier"))
    }
}

fn is_identifier(raw: &str) -> bool {
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|char| char.is_ascii_alphanumeric() || char == '_')
}

fn is_identifier_path(raw: &str) -> bool {
    raw.split('.').all(is_identifier)
}

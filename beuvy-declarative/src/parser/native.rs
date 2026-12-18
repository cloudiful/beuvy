use super::*;
use crate::{NativeBinding, NativePropKind, UiValue, native::PropSource};

pub(super) fn parse(
    node: SourceNode<'_>,
    states: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    let spec = node.registry().spec(node.tag()).ok_or_else(|| {
        dsl_error(
            node,
            format!(
                "unknown local component or unregistered native component <{}>",
                node.tag()
            ),
        )
    })?;
    let mut children = Vec::new();
    let mut named = std::collections::BTreeSet::new();
    for child in node.children() {
        if child.has_tag_name("slot") {
            let name = required_attr(child, "name")?;
            let Some(&slot) = spec.slots.iter().find(|&&s| s == name && s != "default") else {
                return Err(dsl_error(
                    child,
                    format!("unknown named slot {name} on {}", spec.name),
                ));
            };
            if !named.insert(slot) || child.attributes().count() != 1 {
                return Err(dsl_error(
                    child,
                    "duplicate slot or unsupported slot attributes",
                ));
            }
            let mut wrapper = parse_node(child, states)?;
            if let DeclarativeUiNode::Container { kind, outlet, .. } = &mut wrapper {
                *kind = DeclarativeContainerKind::NativeSlot(slot);
                *outlet = None;
            }
            children.push(wrapper);
            continue;
        }
        if child.has_tag_name("script") && node.is_root() {
            continue;
        }
        let parsed = if child.is_element() {
            parse_node(child, states)?
        } else if let Some(text) = super::node::parse_raw_text_child(node, child)? {
            text
        } else {
            continue;
        };
        if !spec.slots.contains(&"default") {
            return Err(dsl_error(
                node,
                format!("{} does not accept default children", spec.name),
            ));
        }
        children.push(parsed);
    }
    if crate::runtime::virtual_view::is_virtual(spec)
        && !matches!(children.as_slice(), [DeclarativeUiNode::Template { for_each, children, .. }] if for_each.key_expr.is_some() && children.len() == 1 && !matches!(children[0], DeclarativeUiNode::Template { .. }))
    {
        return Err(dsl_error(
            node,
            "virtual views require one keyed template with one cell root",
        ));
    }
    validate_conditional_chain(node, &children)?;
    let mut actions = BTreeMap::new();
    let mut props = BTreeMap::new();
    for (attr, raw) in node.attributes() {
        if matches!(
            attr,
            "class" | "v-bind-class" | "v-if" | "v-else-if" | "v-else" | "v-show"
        ) {
            continue;
        }
        if let Some(name) = attr.strip_prefix("v-on-") {
            let Some(&event) = spec.events.iter().find(|&&s| s == name) else {
                return Err(attr_error(node, attr, raw, "unknown native event"));
            };
            let (action_id, params) =
                super::onclick::parse_dispatch_call(node, attr, raw.trim(), name)?;
            actions.insert(
                event,
                DeclarativeEventBinding {
                    kind: DeclarativeEventKind::Native,
                    action_id,
                    params,
                },
            );
            continue;
        }
        let bound = attr.strip_prefix("v-bind-");
        let prop = spec
            .prop(bound.unwrap_or(attr))
            .ok_or_else(|| attr_error(node, attr, raw, "unknown native prop"))?;
        let invalid = || attr_error(node, attr, raw, "wrong native prop type");
        let source = if bound.is_some()
            && is_identifier_path(raw)
            && !matches!(raw, "true" | "false" | "null" | "undefined")
        {
            PropSource::Path(raw.to_owned())
        } else {
            let string = matches!(prop.kind, NativePropKind::String | NativePropKind::Enum(_));
            if string && bound.is_some() {
                return Err(invalid());
            }
            #[cfg(feature = "react")]
            if matches!(node, SourceNode::Tsx(..)) && bound.is_none() && !string {
                return Err(invalid());
            }
            literal(prop.kind, raw).ok_or_else(invalid)?
        };
        if props.insert(prop.name, source).is_some() {
            return Err(attr_error(node, attr, raw, "duplicate native prop"));
        }
    }
    for prop in spec.props {
        if props.contains_key(prop.name) {
            continue;
        }
        if let Some(raw) = prop.default {
            props.insert(
                prop.name,
                literal(prop.kind, raw).expect("validated native default"),
            );
        } else if prop.required {
            return Err(dsl_error(
                node,
                format!("missing required prop {}.{}", spec.name, prop.name),
            ));
        }
    }
    Ok(DeclarativeUiNode::Container {
        node_id: String::new(),
        kind: DeclarativeContainerKind::Generic,
        class: attr(node, "class").unwrap_or_default().to_owned(),
        class_bindings: parse_class_bindings(node, states)?,
        node: parse_node_style(node)?,
        style_binding: None,
        outlet: None,
        native: Some(Box::new(NativeBinding {
            spec,
            props,
            actions,
        })),
        conditional: parse_conditional(node, states)?,
        show_expr: parse_show_attr(node, states)?,
        disabled: false,
        disabled_expr: None,
        label_for: None,
        visual_style: parse_visual_style(node)?,
        state_visual_styles: parse_state_visual_styles(node)?,
        ref_binding: None,
        event_bindings: Vec::new(),
        children,
    })
}

fn literal(kind: NativePropKind, raw: &str) -> Option<PropSource> {
    if !kind.accepts_literal(raw) {
        return None;
    }
    Some(PropSource::Literal(match kind {
        NativePropKind::Number => UiValue::from(raw.parse::<f64>().ok()?),
        NativePropKind::Boolean => UiValue::Bool(raw.parse().ok()?),
        NativePropKind::String | NativePropKind::Enum(_) => UiValue::Text(raw.to_owned()),
    }))
}

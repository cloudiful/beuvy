use crate::ast::{DeclarativeContainerKind, DeclarativeUiNode};
use crate::error::DeclarativeUiAssetLoadError;
use crate::parser::{
    DeclarativeStateSpec, attr, parse_bool_or_condition_attr, parse_child_nodes,
    parse_class_bindings, parse_conditional, parse_event_bindings, parse_node_style,
    parse_node_style_binding, parse_ref_binding, parse_show_attr, parse_state_visual_styles,
    parse_visual_style, reject_legacy_attrs, reject_legacy_bind_attrs, reject_style_attrs_except,
};
use roxmltree::Node as XmlNode;
use std::collections::BTreeMap;

pub(crate) fn parse_declarative_container_node(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    reject_legacy_attrs(node, &["visible"])?;
    reject_legacy_bind_attrs(node)?;
    reject_style_attrs_except(node, &["style"])?;

    let kind = match node.tag_name().name() {
        "form" => DeclarativeContainerKind::Form,
        "fieldset" => DeclarativeContainerKind::Fieldset,
        "label" => DeclarativeContainerKind::Label,
        "ul" => DeclarativeContainerKind::UnorderedList,
        "ol" => DeclarativeContainerKind::OrderedList,
        "li" => DeclarativeContainerKind::ListItem,
        "table" => DeclarativeContainerKind::Table,
        "thead" => DeclarativeContainerKind::TableHead,
        "tbody" => DeclarativeContainerKind::TableBody,
        "tfoot" => DeclarativeContainerKind::TableFoot,
        "tr" => DeclarativeContainerKind::TableRow,
        "th" => DeclarativeContainerKind::TableHeaderCell,
        "td" => DeclarativeContainerKind::TableCell,
        _ => DeclarativeContainerKind::Generic,
    };
    let (disabled, disabled_expr) = if matches!(kind, DeclarativeContainerKind::Fieldset) {
        parse_bool_or_condition_attr(node, "disabled", state_specs)?
    } else {
        (false, None)
    };

    Ok(DeclarativeUiNode::Container {
        node_id: String::new(),
        kind,
        class: attr(node, "class").unwrap_or_default().to_string(),
        class_bindings: parse_class_bindings(node, state_specs)?,
        node: parse_node_style(node)?,
        style_binding: parse_node_style_binding(node)?,
        outlet: attr(node, "slot").map(str::to_string),
        conditional: parse_conditional(node, state_specs)?,
        show_expr: parse_show_attr(node, state_specs)?,
        disabled,
        disabled_expr,
        label_for: matches!(kind, DeclarativeContainerKind::Label)
            .then(|| attr(node, "for").map(str::to_string))
            .flatten(),
        visual_style: parse_visual_style(node)?,
        state_visual_styles: parse_state_visual_styles(node)?,
        ref_binding: parse_ref_binding(node)?,
        event_bindings: parse_event_bindings(node)?,
        children: parse_child_nodes(node, state_specs)?,
    })
}

#[cfg(test)]
mod tests {
    use crate::{DeclarativeContainerKind, DeclarativeRuntimeExpr, DeclarativeUiNode, parse_declarative_ui_asset};

    #[test]
    fn style_binding_parses_for_container_nodes() {
        let asset = parse_declarative_ui_asset(
            r#"<template><section :style="{ left: popup.left, top: popup.top }" /></template>"#,
        )
        .expect("container with style binding should parse");

        let DeclarativeUiNode::Container { style_binding, .. } = asset.root else {
            panic!("expected container node");
        };
        let style_binding = style_binding.expect("style binding");
        assert!(matches!(
            style_binding.left,
            Some(DeclarativeRuntimeExpr::FieldAccess { .. })
        ));
        assert!(matches!(
            style_binding.top,
            Some(DeclarativeRuntimeExpr::FieldAccess { .. })
        ));
    }

    #[test]
    fn label_parses_as_container_kind() {
        let asset = parse_declarative_ui_asset(
            r#"<template><label for="pilot"><input name="pilot" /></label></template>"#,
        )
        .expect("label should parse");

        let DeclarativeUiNode::Container {
            kind,
            label_for,
            children,
            ..
        } = asset.root
        else {
            panic!("expected container node");
        };
        assert_eq!(kind, DeclarativeContainerKind::Label);
        assert_eq!(label_for.as_deref(), Some("pilot"));
        assert_eq!(children.len(), 1);
    }

    #[test]
    fn fieldset_parses_disabled_attr() {
        let asset =
            parse_declarative_ui_asset(r#"<template><fieldset disabled="" /></template>"#)
                .expect("fieldset should parse");

        let DeclarativeUiNode::Container { kind, disabled, .. } = asset.root else {
            panic!("expected container node");
        };
        assert_eq!(kind, DeclarativeContainerKind::Fieldset);
        assert!(disabled);
    }

    #[test]
    fn table_tags_parse_to_expected_container_kinds_and_nesting() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <thead><tr><th>H1</th><th>H2</th></tr></thead>
                <tbody><tr><td>A</td><td>B</td></tr></tbody>
                <tfoot><tr><td>F1</td><td>F2</td></tr></tfoot>
              </table>
            </template>
            "#,
        )
        .expect("table should parse");

        let DeclarativeUiNode::Container { kind, children, .. } = asset.root else {
            panic!("expected table container");
        };
        assert_eq!(kind, DeclarativeContainerKind::Table);
        assert_eq!(children.len(), 3);

        let DeclarativeUiNode::Container { kind: head_kind, children: head_children, .. } = &children[0] else {
            panic!("expected thead");
        };
        assert_eq!(*head_kind, DeclarativeContainerKind::TableHead);
        let DeclarativeUiNode::Container { kind: row_kind, children: row_cells, .. } = &head_children[0] else {
            panic!("expected thead tr");
        };
        assert_eq!(*row_kind, DeclarativeContainerKind::TableRow);
        assert!(row_cells.iter().all(|cell| matches!(
            cell,
            DeclarativeUiNode::Container { kind: DeclarativeContainerKind::TableHeaderCell, .. }
        )));

        let DeclarativeUiNode::Container { kind: body_kind, children: body_children, .. } = &children[1] else {
            panic!("expected tbody");
        };
        assert_eq!(*body_kind, DeclarativeContainerKind::TableBody);
        let DeclarativeUiNode::Container { kind: body_row_kind, children: body_cells, .. } = &body_children[0] else {
            panic!("expected tbody tr");
        };
        assert_eq!(*body_row_kind, DeclarativeContainerKind::TableRow);
        assert!(body_cells.iter().all(|cell| matches!(
            cell,
            DeclarativeUiNode::Container { kind: DeclarativeContainerKind::TableCell, .. }
        )));

        let DeclarativeUiNode::Container { kind: foot_kind, .. } = &children[2] else {
            panic!("expected tfoot");
        };
        assert_eq!(*foot_kind, DeclarativeContainerKind::TableFoot);
    }

    #[test]
    fn table_cells_support_nested_controls_and_bindings() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <tbody>
                  <tr>
                    <td><span>text</span></td>
                    <td><button>Action</button></td>
                    <td><input name="field" /></td>
                  </tr>
                  <tr>
                    <td v-if="show">conditional</td>
                    <td v-show="visible">shown</td>
                  </tr>
                </tbody>
              </table>
            </template>
            "#,
        )
        .expect("table mixed content should parse");

        let DeclarativeUiNode::Container { children, .. } = asset.root else {
            panic!("expected table");
        };
        let tbody = &children[0];
        let DeclarativeUiNode::Container { children: rows, .. } = tbody else {
            panic!("expected tbody");
        };
        assert_eq!(rows.len(), 2);
        let DeclarativeUiNode::Container { children: first_cells, .. } = &rows[0] else {
            panic!("expected first row");
        };
        assert_eq!(first_cells.len(), 3);
        // first cell contains <span>
        let DeclarativeUiNode::Container { children: span_children, .. } = &first_cells[0] else {
            panic!("expected first td");
        };
        assert!(matches!(span_children[0], DeclarativeUiNode::Text { .. }));
        // second cell contains <button>
        let DeclarativeUiNode::Container { children: button_children, .. } = &first_cells[1] else {
            panic!("expected second td");
        };
        assert!(matches!(button_children[0], DeclarativeUiNode::Button { .. }));
        // third cell contains <input>
        let DeclarativeUiNode::Container { children: input_children, .. } = &first_cells[2] else {
            panic!("expected third td");
        };
        assert!(matches!(input_children[0], DeclarativeUiNode::Input { .. }));
        // conditional and v-show cells in second row
        let DeclarativeUiNode::Container { children: second_cells, .. } = &rows[1] else {
            panic!("expected second row");
        };
        assert_eq!(second_cells.len(), 2);
    }

    #[test]
    fn table_template_v_for_parses_expected_structure() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <tbody>
                  <template v-for="row in rows">
                    <tr><td>{{ row.name }}</td><td>{{ row.count }}</td></tr>
                  </template>
                </tbody>
              </table>
            </template>
            "#,
        )
        .expect("table v-for should parse");

        let DeclarativeUiNode::Container { children, .. } = asset.root else {
            panic!("expected table");
        };
        let DeclarativeUiNode::Container { children: body_children, .. } = &children[0] else {
            panic!("expected tbody");
        };
        assert_eq!(body_children.len(), 1);
        let DeclarativeUiNode::Template { for_each, children: tmpl_children, .. } = &body_children[0] else {
            panic!("expected template");
        };
        assert_eq!(for_each.source, "rows");
        assert_eq!(for_each.item_alias, "row");
        let DeclarativeUiNode::Container { kind, children: row_cells, .. } = &tmpl_children[0] else {
            panic!("expected tr inside template");
        };
        assert_eq!(*kind, DeclarativeContainerKind::TableRow);
        assert_eq!(row_cells.len(), 2);
    }
}

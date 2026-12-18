use crate::ast::{DeclarativeContainerKind, DeclarativeUiNode};
use crate::error::DeclarativeUiAssetLoadError;
use crate::parser::SourceNode;
use crate::parser::{
    DeclarativeStateSpec, attr, attr_error, dsl_error, parse_bool_or_condition_attr,
    parse_child_nodes, parse_class_bindings, parse_conditional, parse_event_bindings,
    parse_node_style, parse_node_style_binding, parse_ref_binding, parse_show_attr,
    parse_state_visual_styles, parse_visual_style, reject_legacy_attrs, reject_legacy_bind_attrs,
    reject_style_attrs_except,
};
use std::collections::BTreeMap;

pub(crate) fn parse_declarative_container_node(
    node: SourceNode<'_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    reject_legacy_attrs(node, &["visible"])?;
    reject_legacy_bind_attrs(node)?;
    reject_style_attrs_except(node, &["style"])?;

    let kind = match node.tag() {
        "form" => DeclarativeContainerKind::Form,
        "fieldset" => DeclarativeContainerKind::Fieldset,
        "label" => DeclarativeContainerKind::Label,
        "ul" => DeclarativeContainerKind::UnorderedList,
        "ol" => DeclarativeContainerKind::OrderedList,
        "li" => DeclarativeContainerKind::ListItem,
        "table" => DeclarativeContainerKind::Table,
        "caption" => DeclarativeContainerKind::TableCaption,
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

    if matches!(
        kind,
        DeclarativeContainerKind::TableCell | DeclarativeContainerKind::TableHeaderCell
    ) && attr(node, "rowspan").is_some()
    {
        return Err(dsl_error(
            node,
            "rowspan is not supported on <td> and <th> (only colspan is supported)",
        ));
    }
    // also reject rowspan on other elements? treat as unsupported as well
    if attr(node, "rowspan").is_some() {
        return Err(dsl_error(node, "rowspan is not supported"));
    }
    if attr(node, "colspan").is_some()
        && !matches!(
            kind,
            DeclarativeContainerKind::TableCell | DeclarativeContainerKind::TableHeaderCell
        )
    {
        return Err(attr_error(
            node,
            "colspan",
            attr(node, "colspan").unwrap_or_default(),
            "colspan is only supported on <td> and <th>",
        ));
    }

    let mut node_style = parse_node_style(node)?;
    if let Some(raw) = attr(node, "colspan") {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(attr_error(
                node,
                "colspan",
                raw,
                "colspan must be a positive integer",
            ));
        }
        let span: u16 = trimmed
            .parse()
            .map_err(|_| attr_error(node, "colspan", raw, "colspan must be a positive integer"))?;
        if span == 0 {
            return Err(attr_error(
                node,
                "colspan",
                raw,
                "colspan must be a positive integer",
            ));
        }
        if node_style.flex_grow.is_none() {
            node_style.flex_grow = Some(span as f32);
        }
        match &mut node_style.grid_column {
            None => {
                node_style.grid_column = Some(beuvy_runtime::utility::UtilityGridPlacement {
                    start: None,
                    end: None,
                    span: Some(span),
                });
            }
            Some(placement) => {
                if placement.span.is_none() {
                    placement.span = Some(span);
                }
            }
        }
    }

    Ok(DeclarativeUiNode::Container {
        node_id: String::new(),
        kind,
        class: attr(node, "class").unwrap_or_default().to_string(),
        class_bindings: parse_class_bindings(node, state_specs)?,
        node: node_style,
        style_binding: parse_node_style_binding(node)?,
        outlet: attr(node, "slot").map(str::to_string),
        native: None,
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
    use crate::{
        DeclarativeContainerKind, DeclarativeRuntimeExpr, DeclarativeUiNode,
        parse_declarative_ui_asset,
    };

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
        let asset = parse_declarative_ui_asset(r#"<template><fieldset disabled="" /></template>"#)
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

        let DeclarativeUiNode::Container {
            kind: head_kind,
            children: head_children,
            ..
        } = &children[0]
        else {
            panic!("expected thead");
        };
        assert_eq!(*head_kind, DeclarativeContainerKind::TableHead);
        let DeclarativeUiNode::Container {
            kind: row_kind,
            children: row_cells,
            ..
        } = &head_children[0]
        else {
            panic!("expected thead tr");
        };
        assert_eq!(*row_kind, DeclarativeContainerKind::TableRow);
        assert!(row_cells.iter().all(|cell| matches!(
            cell,
            DeclarativeUiNode::Container {
                kind: DeclarativeContainerKind::TableHeaderCell,
                ..
            }
        )));

        let DeclarativeUiNode::Container {
            kind: body_kind,
            children: body_children,
            ..
        } = &children[1]
        else {
            panic!("expected tbody");
        };
        assert_eq!(*body_kind, DeclarativeContainerKind::TableBody);
        let DeclarativeUiNode::Container {
            kind: body_row_kind,
            children: body_cells,
            ..
        } = &body_children[0]
        else {
            panic!("expected tbody tr");
        };
        assert_eq!(*body_row_kind, DeclarativeContainerKind::TableRow);
        assert!(body_cells.iter().all(|cell| matches!(
            cell,
            DeclarativeUiNode::Container {
                kind: DeclarativeContainerKind::TableCell,
                ..
            }
        )));

        let DeclarativeUiNode::Container {
            kind: foot_kind, ..
        } = &children[2]
        else {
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
        let DeclarativeUiNode::Container {
            children: first_cells,
            ..
        } = &rows[0]
        else {
            panic!("expected first row");
        };
        assert_eq!(first_cells.len(), 3);
        // first cell contains <span>
        let DeclarativeUiNode::Container {
            children: span_children,
            ..
        } = &first_cells[0]
        else {
            panic!("expected first td");
        };
        assert!(matches!(span_children[0], DeclarativeUiNode::Text { .. }));
        // second cell contains <button>
        let DeclarativeUiNode::Container {
            children: button_children,
            ..
        } = &first_cells[1]
        else {
            panic!("expected second td");
        };
        assert!(matches!(
            button_children[0],
            DeclarativeUiNode::Button { .. }
        ));
        // third cell contains <input>
        let DeclarativeUiNode::Container {
            children: input_children,
            ..
        } = &first_cells[2]
        else {
            panic!("expected third td");
        };
        assert!(matches!(input_children[0], DeclarativeUiNode::Input { .. }));
        // conditional and v-show cells in second row
        let DeclarativeUiNode::Container {
            children: second_cells,
            ..
        } = &rows[1]
        else {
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
        let DeclarativeUiNode::Container {
            children: body_children,
            ..
        } = &children[0]
        else {
            panic!("expected tbody");
        };
        assert_eq!(body_children.len(), 1);
        let DeclarativeUiNode::Template {
            for_each,
            children: tmpl_children,
            ..
        } = &body_children[0]
        else {
            panic!("expected template");
        };
        assert_eq!(for_each.source, "rows");
        assert_eq!(for_each.item_alias, "row");
        let DeclarativeUiNode::Container {
            kind,
            children: row_cells,
            ..
        } = &tmpl_children[0]
        else {
            panic!("expected tr inside template");
        };
        assert_eq!(*kind, DeclarativeContainerKind::TableRow);
        assert_eq!(row_cells.len(), 2);
    }

    #[test]
    fn caption_parses_to_table_caption_kind() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <caption>Inventory caption</caption>
                <thead><tr><th>H</th></tr></thead>
              </table>
            </template>
            "#,
        )
        .expect("caption should parse");
        let DeclarativeUiNode::Container { kind, children, .. } = asset.root else {
            panic!("expected table");
        };
        assert_eq!(kind, DeclarativeContainerKind::Table);
        // caption is first child
        let DeclarativeUiNode::Container {
            kind: caption_kind,
            children: caption_children,
            ..
        } = &children[0]
        else {
            panic!("expected caption");
        };
        assert_eq!(*caption_kind, DeclarativeContainerKind::TableCaption);
        assert_eq!(caption_children.len(), 1);
        assert!(matches!(
            caption_children[0],
            DeclarativeUiNode::Text { .. }
        ));
    }

    #[test]
    fn caption_supports_children_and_nesting() {
        let asset = parse_declarative_ui_asset(
            r#"
            <template>
              <table>
                <caption><span>Title</span> caption</caption>
                <tbody><tr><td>A</td></tr></tbody>
              </table>
            </template>
            "#,
        )
        .expect("caption with children should parse");
        let DeclarativeUiNode::Container { children, .. } = asset.root else {
            panic!("expected table");
        };
        let DeclarativeUiNode::Container {
            kind,
            children: cap_children,
            ..
        } = &children[0]
        else {
            panic!("expected caption");
        };
        assert_eq!(*kind, DeclarativeContainerKind::TableCaption);
        assert_eq!(cap_children.len(), 2);
    }

    #[test]
    fn colspan_sets_flex_grow_and_grid_column_span() {
        let asset = parse_declarative_ui_asset(
            r#"<template><table><tbody><tr><td colspan="3">span</td><td>other</td></tr></tbody></table></template>"#,
        )
        .expect("colspan should parse");
        let DeclarativeUiNode::Container { children, .. } = asset.root else {
            panic!("expected table");
        };
        let DeclarativeUiNode::Container {
            children: body_children,
            ..
        } = &children[0]
        else {
            panic!("expected tbody");
        };
        let DeclarativeUiNode::Container {
            children: row_cells,
            ..
        } = &body_children[0]
        else {
            panic!("expected tr");
        };
        let DeclarativeUiNode::Container { node, .. } = &row_cells[0] else {
            panic!("expected first td");
        };
        assert_eq!(node.flex_grow, Some(3.0));
        assert_eq!(
            node.grid_column,
            Some(beuvy_runtime::utility::UtilityGridPlacement {
                start: None,
                end: None,
                span: Some(3)
            })
        );
        // second cell without colspan should have default None grid_column and flex_grow derived from default handling not class
        let DeclarativeUiNode::Container {
            node: second_node, ..
        } = &row_cells[1]
        else {
            panic!("expected second td");
        };
        assert_eq!(second_node.grid_column, None);
    }

    #[test]
    fn colspan_class_override_preserves_explicit_values() {
        let asset = parse_declarative_ui_asset(
            r#"<template><table><tbody><tr><td colspan="3" class="grow-0 col-span-2 col-start-2">span</td></tr></tbody></table></template>"#,
        )
        .expect("colspan with class override should parse");
        let DeclarativeUiNode::Container { children, .. } = asset.root else {
            panic!("expected table");
        };
        let DeclarativeUiNode::Container {
            children: body_children,
            ..
        } = &children[0]
        else {
            panic!("expected tbody");
        };
        let DeclarativeUiNode::Container {
            children: row_cells,
            ..
        } = &body_children[0]
        else {
            panic!("expected tr");
        };
        let DeclarativeUiNode::Container { node, .. } = &row_cells[0] else {
            panic!("expected td");
        };
        // flex_grow explicit from grow-0 should win over colspan default 3
        assert_eq!(node.flex_grow, Some(0.0));
        // grid_column from class sets start 2 and span 2; colspan span 3 should not overwrite because span already Some
        assert_eq!(node.grid_column.as_ref().unwrap().start, Some(2));
        assert_eq!(node.grid_column.as_ref().unwrap().span, Some(2));
    }

    #[test]
    fn colspan_invalid_values_are_rejected() {
        for raw in ["0", "-1", "foo", ""] {
            let src = format!(
                r#"<template><table><tbody><tr><td colspan="{raw}">x</td></tr></tbody></table></template>"#
            );
            let err = parse_declarative_ui_asset(&src).expect_err("invalid colspan should fail");
            assert!(
                err.to_string()
                    .contains("colspan must be a positive integer"),
                "error for {raw}: {err}"
            );
        }
    }

    #[test]
    fn rowspan_is_rejected_with_explicit_error() {
        let err = parse_declarative_ui_asset(
            r#"<template><table><tbody><tr><td rowspan="2">x</td></tr></tbody></table></template>"#,
        )
        .expect_err("rowspan should be rejected");
        let msg = err.to_string();
        assert!(msg.contains("rowspan"), "rowspan error missing: {msg}");
        assert!(
            msg.contains("not supported"),
            "unsupported message missing: {msg}"
        );

        // th rowspan also rejected
        let err2 = parse_declarative_ui_asset(
            r#"<template><table><thead><tr><th rowspan="2">h</th></tr></thead></table></template>"#,
        )
        .expect_err("th rowspan should be rejected");
        assert!(err2.to_string().contains("rowspan"));
    }

    #[test]
    fn colspan_on_non_cell_is_rejected() {
        let err = parse_declarative_ui_asset(r#"<template><div colspan="2">x</div></template>"#)
            .expect_err("non-cell colspan should fail");
        assert!(err.to_string().contains("colspan"));
    }
}

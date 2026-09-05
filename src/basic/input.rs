use crate::ast::DeclarativeUiNode;
use crate::error::DeclarativeUiAssetLoadError;
use crate::parser::{
    DeclarativeStateSpec, attr, attr_error, bound_attr, model_attr, parse_binding_path_expr,
    parse_bool_or_condition_attr, parse_class_bindings, parse_conditional, parse_event_bindings,
    parse_mustache_expr, parse_node_style, parse_node_style_binding, parse_ref_binding,
    parse_show_attr, parse_state_visual_styles, parse_usize, parse_visual_style,
    reject_legacy_attrs, reject_legacy_bind_attrs, reject_style_attrs_except,
};
use beuvy_runtime::input::InputType;
use roxmltree::Node as XmlNode;
use std::collections::BTreeMap;

pub(crate) fn parse_declarative_input_node(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    reject_legacy_attrs(node, &["visible"])?;
    reject_legacy_bind_attrs(node)?;
    reject_style_attrs_except(node, &["size", "style"])?;
    match attr(node, "type").unwrap_or("text") {
        "date" => return parse_declarative_date_picker_node(node, state_specs),
        "time" => return parse_declarative_time_picker_node(node, state_specs),
        "datetime-local" => {
            return Err(attr_error(
                node,
                "type",
                "datetime-local",
                "input type \"datetime-local\" is not supported in this phase; use type=\"date\" or type=\"time\"",
            ));
        }
        _ => {}
    }
    let input_type = parse_input_type(node)?;
    let (checked, checked_binding) = parse_checked_attr(node, state_specs)?;
    let value_attr = node.attribute("value").unwrap_or_default();
    let value_binding = bound_attr(node, "value")
        .map(|expr| parse_binding_path_expr(node, ":value", expr))
        .transpose()?;
    let model_binding = model_attr(node)
        .map(|expr| parse_binding_path_expr(node, "v-model", expr))
        .transpose()?;
    if checked_binding.is_some() && model_binding.is_some() {
        return Err(attr_error(
            node,
            "checked",
            attr(node, "checked").unwrap_or_default(),
            "checked and v-model cannot be used together",
        ));
    }
    if checked && (checked_binding.is_some() || model_binding.is_some()) {
        return Err(attr_error(
            node,
            "checked",
            attr(node, "checked").unwrap_or_default(),
            "static checked cannot be used with :checked or v-model",
        ));
    }
    if matches!(input_type, InputType::Radio) {
        if attr(node, "name").unwrap_or_default().trim().is_empty() {
            return Err(attr_error(node, "name", "", "radio input requires name"));
        }
        if value_attr.trim().is_empty() {
            return Err(attr_error(
                node,
                "value",
                value_attr,
                "radio input requires value",
            ));
        }
    }
    let value = if matches!(input_type, InputType::Radio) {
        value_attr.to_string()
    } else if value_binding.is_some() || model_binding.is_some() {
        String::new()
    } else if let Some(expr) = parse_mustache_expr(value_attr) {
        return Err(attr_error(
            node,
            "value",
            expr,
            "use :value or v-model for bound values",
        ));
    } else {
        value_attr.to_string()
    };
    let size_chars = attr(node, "size")
        .map(|raw| parse_usize(node, "size", raw))
        .transpose()?;
    let rows = attr(node, "rows")
        .map(|raw| parse_usize(node, "rows", raw))
        .transpose()?;
    let (disabled, disabled_expr) = parse_bool_or_condition_attr(node, "disabled", state_specs)?;
    let show_expr = parse_show_attr(node, state_specs)?;
    Ok(DeclarativeUiNode::Input {
        node_id: String::new(),
        name: attr(node, "name").unwrap_or_default().to_string(),
        input_type,
        class: attr(node, "class").unwrap_or_default().to_string(),
        class_bindings: parse_class_bindings(node, state_specs)?,
        conditional: parse_conditional(node, state_specs)?,
        value,
        checked,
        checked_binding,
        value_binding,
        model_binding,
        ref_binding: parse_ref_binding(node)?,
        event_bindings: parse_event_bindings(node)?,
        style_binding: parse_node_style_binding(node)?,
        placeholder: node
            .attribute("placeholder")
            .unwrap_or_default()
            .to_string(),
        size_chars,
        rows,
        min: parse_f32_attr(node, "min")?,
        max: parse_f32_attr(node, "max")?,
        step: parse_f32_attr(node, "step")?,
        node_override: Some(parse_node_style(node)?),
        visual_style: parse_visual_style(node)?,
        state_visual_styles: parse_state_visual_styles(node)?,
        disabled,
        disabled_expr,
        show_expr,
    })
}

pub(crate) fn parse_declarative_textarea_node(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    if matches!(
        attr(node, "type").unwrap_or("text"),
        "date" | "time" | "datetime-local"
    ) {
        return Err(attr_error(
            node,
            "type",
            attr(node, "type").unwrap_or_default(),
            "<textarea> does not support date/time types",
        ));
    }
    let parsed = parse_declarative_input_node(node, state_specs)?;
    let DeclarativeUiNode::Input {
        node_id,
        name,
        class,
        class_bindings,
        conditional,
        value,
        checked: _,
        checked_binding: _,
        value_binding,
        model_binding,
        ref_binding,
        event_bindings,
        style_binding,
        placeholder,
        size_chars,
        rows,
        node_override,
        visual_style,
        state_visual_styles,
        disabled,
        disabled_expr,
        show_expr,
        ..
    } = parsed
    else {
        return Err(attr_error(
            node,
            "type",
            attr(node, "type").unwrap_or_default(),
            "<textarea> does not support date/time types",
        ));
    };

    Ok(DeclarativeUiNode::Input {
        node_id,
        name,
        input_type: InputType::Textarea,
        class,
        class_bindings,
        conditional,
        value,
        checked: false,
        checked_binding: None,
        value_binding,
        model_binding,
        ref_binding,
        event_bindings,
        style_binding,
        placeholder,
        size_chars,
        rows,
        min: None,
        max: None,
        step: None,
        node_override,
        visual_style,
        state_visual_styles,
        disabled,
        disabled_expr,
        show_expr,
    })
}

fn parse_input_type(node: XmlNode<'_, '_>) -> Result<InputType, DeclarativeUiAssetLoadError> {
    match attr(node, "type").unwrap_or("text") {
        "" | "text" => Ok(InputType::Text),
        "textarea" => Ok(InputType::Textarea),
        "number" => Ok(InputType::Number),
        "range" => Ok(InputType::Range),
        "checkbox" => Ok(InputType::Checkbox),
        "radio" => Ok(InputType::Radio),
        "password" => Ok(InputType::Password),
        raw => Err(attr_error(
            node,
            "type",
            raw,
            "expected text, textarea, number, range, checkbox, radio, password, date, or time (datetime-local is not supported in this phase)",
        )),
    }
}

fn parse_declarative_date_picker_node(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    let common = parse_picker_common(node, state_specs, PickerKind::Date)?;
    let min = parse_iso_bound_attr(node, "min")?;
    let max = parse_iso_bound_attr(node, "max")?;
    validate_date_bounds(node, min.as_deref(), max.as_deref())?;
    // `step` on date means days and has no picker mapping yet; ignore leniently
    // like other meaningless input attrs (e.g. `size` on checkbox).
    let (disabled, disabled_expr) = parse_bool_or_condition_attr(node, "disabled", state_specs)?;
    let show_expr = parse_show_attr(node, state_specs)?;
    Ok(DeclarativeUiNode::DatePicker {
        node_id: String::new(),
        name: common.name,
        class: common.class,
        class_bindings: common.class_bindings,
        conditional: common.conditional,
        value: common.value,
        value_binding: common.value_binding,
        model_binding: common.model_binding,
        ref_binding: common.ref_binding,
        event_bindings: common.event_bindings,
        style_binding: common.style_binding,
        min,
        max,
        disabled,
        disabled_expr,
        show_expr,
    })
}

fn parse_declarative_time_picker_node(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<DeclarativeUiNode, DeclarativeUiAssetLoadError> {
    let common = parse_picker_common(node, state_specs, PickerKind::Time)?;
    let min = parse_iso_bound_attr(node, "min")?;
    let max = parse_iso_bound_attr(node, "max")?;
    validate_time_bounds(node, min.as_deref(), max.as_deref())?;
    let step = parse_time_step_attr(node)?;
    let (disabled, disabled_expr) = parse_bool_or_condition_attr(node, "disabled", state_specs)?;
    let show_expr = parse_show_attr(node, state_specs)?;
    Ok(DeclarativeUiNode::TimePicker {
        node_id: String::new(),
        name: common.name,
        class: common.class,
        class_bindings: common.class_bindings,
        conditional: common.conditional,
        value: common.value,
        value_binding: common.value_binding,
        model_binding: common.model_binding,
        ref_binding: common.ref_binding,
        event_bindings: common.event_bindings,
        style_binding: common.style_binding,
        min,
        max,
        step,
        disabled,
        disabled_expr,
        show_expr,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PickerKind {
    Date,
    Time,
}

struct PickerCommon {
    name: String,
    class: String,
    class_bindings: Vec<crate::ast::DeclarativeClassBinding>,
    conditional: crate::ast::DeclarativeConditional,
    value: String,
    value_binding: Option<String>,
    model_binding: Option<String>,
    ref_binding: Option<crate::ast::DeclarativeRefSource>,
    event_bindings: Vec<crate::ast::DeclarativeEventBinding>,
    style_binding: Option<crate::ast::DeclarativeNodeStyleBinding>,
}

fn parse_picker_common(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
    kind: PickerKind,
) -> Result<PickerCommon, DeclarativeUiAssetLoadError> {
    if node.attribute("checked").is_some() || bound_attr(node, "checked").is_some() {
        return Err(attr_error(
            node,
            "checked",
            attr(node, "checked").unwrap_or_default(),
            match kind {
                PickerKind::Date => "checked is not supported on date pickers",
                PickerKind::Time => "checked is not supported on time pickers",
            },
        ));
    }
    let value_attr = node.attribute("value").unwrap_or_default();
    let value_binding = bound_attr(node, "value")
        .map(|expr| parse_binding_path_expr(node, ":value", expr))
        .transpose()?;
    let model_binding = model_attr(node)
        .map(|expr| parse_binding_path_expr(node, "v-model", expr))
        .transpose()?;
    let value = if value_binding.is_some() || model_binding.is_some() {
        String::new()
    } else if let Some(expr) = parse_mustache_expr(value_attr) {
        return Err(attr_error(
            node,
            "value",
            expr,
            "use :value or v-model for bound values",
        ));
    } else {
        value_attr.to_string()
    };
    Ok(PickerCommon {
        name: attr(node, "name").unwrap_or_default().to_string(),
        class: attr(node, "class").unwrap_or_default().to_string(),
        class_bindings: parse_class_bindings(node, state_specs)?,
        conditional: parse_conditional(node, state_specs)?,
        value,
        value_binding,
        model_binding,
        ref_binding: parse_ref_binding(node)?,
        event_bindings: parse_event_bindings(node)?,
        style_binding: parse_node_style_binding(node)?,
    })
}

fn parse_iso_bound_attr(
    node: XmlNode<'_, '_>,
    name: &str,
) -> Result<Option<String>, DeclarativeUiAssetLoadError> {
    let raw = attr(node, name).unwrap_or_default();
    if raw.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(raw.trim().to_string()))
}

fn validate_date_bounds(
    node: XmlNode<'_, '_>,
    min: Option<&str>,
    max: Option<&str>,
) -> Result<(), DeclarativeUiAssetLoadError> {
    let min_value = min
        .map(|raw| {
            beuvy_components::DateValue::from_iso(raw)
                .map_err(|error| attr_error(node, "min", raw, &error.to_string()))
        })
        .transpose()?;
    let max_value = max
        .map(|raw| {
            beuvy_components::DateValue::from_iso(raw)
                .map_err(|error| attr_error(node, "max", raw, &error.to_string()))
        })
        .transpose()?;
    if let (Some(min_value), Some(max_value)) = (min_value, max_value)
        && min_value > max_value
    {
        return Err(attr_error(
            node,
            "max",
            max.unwrap_or_default(),
            "max must not be earlier than min",
        ));
    }
    Ok(())
}

fn validate_time_bounds(
    node: XmlNode<'_, '_>,
    min: Option<&str>,
    max: Option<&str>,
) -> Result<(), DeclarativeUiAssetLoadError> {
    let min_value = min
        .map(|raw| {
            beuvy_components::TimeValue::from_iso(raw)
                .map_err(|error| attr_error(node, "min", raw, &error.to_string()))
        })
        .transpose()?;
    let max_value = max
        .map(|raw| {
            beuvy_components::TimeValue::from_iso(raw)
                .map_err(|error| attr_error(node, "max", raw, &error.to_string()))
        })
        .transpose()?;
    if let (Some(min_value), Some(max_value)) = (min_value, max_value)
        && min_value > max_value
    {
        return Err(attr_error(
            node,
            "max",
            max.unwrap_or_default(),
            "max must not be earlier than min",
        ));
    }
    Ok(())
}

fn parse_time_step_attr(
    node: XmlNode<'_, '_>,
) -> Result<Option<f32>, DeclarativeUiAssetLoadError> {
    let Some(raw) = attr(node, "step") else {
        return Ok(None);
    };
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let value: f32 = raw
        .parse()
        .map_err(|_| attr_error(node, "step", raw, "expected number"))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(attr_error(
            node,
            "step",
            raw,
            "expected positive number of seconds",
        ));
    }
    Ok(Some(value))
}

fn parse_checked_attr(
    node: XmlNode<'_, '_>,
    state_specs: &BTreeMap<String, DeclarativeStateSpec>,
) -> Result<(bool, Option<String>), DeclarativeUiAssetLoadError> {
    if let Some(raw) = bound_attr(node, "checked") {
        return Ok((false, Some(parse_binding_path_expr(node, ":checked", raw)?)));
    }
    let (checked, checked_expr) = parse_bool_or_condition_attr(node, "checked", state_specs)?;
    let checked_binding = match checked_expr {
        Some(crate::DeclarativeConditionExpr::Binding(path)) => Some(path),
        Some(_) => {
            return Err(attr_error(
                node,
                "checked",
                attr(node, "checked").unwrap_or_default(),
                "checked only supports direct binding paths",
            ));
        }
        None => None,
    };
    Ok((checked, checked_binding))
}

fn parse_f32_attr(
    node: XmlNode<'_, '_>,
    name: &str,
) -> Result<Option<f32>, DeclarativeUiAssetLoadError> {
    let raw = attr(node, name).unwrap_or_default();
    if raw.trim().is_empty() {
        return Ok(None);
    }
    raw.parse::<f32>()
        .map(Some)
        .map_err(|_| attr_error(node, name, raw, "expected number"))
}

#[cfg(test)]
mod tests {
    use crate::ast::DeclarativeRefSource;
    use crate::{
        DeclarativeActionSpec, DeclarativeConditionExpr, DeclarativeEventKind, DeclarativeUiNode,
        parse_declarative_ui_asset, set_action_resolver,
    };
    use beuvy_runtime::input::InputType;

    fn install_test_action_resolver() {
        set_action_resolver(|name| match name {
            "settingInput" => Some(DeclarativeActionSpec {
                action_id: "setting.input",
                param_names: vec!["key"],
            }),
            "settingChange" => Some(DeclarativeActionSpec {
                action_id: "setting.change",
                param_names: vec!["key"],
            }),
            "uiScroll" => Some(DeclarativeActionSpec {
                action_id: "ui.scroll",
                param_names: vec!["key"],
            }),
            "uiWheel" => Some(DeclarativeActionSpec {
                action_id: "ui.wheel",
                param_names: vec!["key"],
            }),
            _ => None,
        });
    }

    #[test]
    fn input_defaults_to_text() {
        let asset = parse_declarative_ui_asset(r#"<template><input name="label" /></template>"#)
            .expect("input should parse");
        let DeclarativeUiNode::Input { input_type, .. } = asset.root else {
            panic!("expected input node");
        };
        assert_eq!(input_type, InputType::Text);
    }

    #[test]
    fn range_input_parses_numeric_attrs_and_binding() {
        install_test_action_resolver();
        let asset = parse_declarative_ui_asset(
            r#"
<template>
  <input type="range" name="volume" :value="settings.volume" min="0" max="100" step="5" @input="settingInput(settings.key)" />
</template>
"#,
        )
        .expect("range input should parse");
        let DeclarativeUiNode::Input {
            input_type,
            value_binding,
            min,
            max,
            step,
            ..
        } = asset.root
        else {
            panic!("expected input node");
        };
        assert_eq!(input_type, InputType::Range);
        assert_eq!(value_binding.as_deref(), Some("settings.volume"));
        assert_eq!(min, Some(0.0));
        assert_eq!(max, Some(100.0));
        assert_eq!(step, Some(5.0));
    }

    #[test]
    fn vue_event_attrs_parse_to_event_bindings() {
        install_test_action_resolver();
        let asset = parse_declarative_ui_asset(
            r#"
<template>
  <input @input="settingInput(settings.key)" @change="settingChange(settings.key)" @scroll="uiScroll(settings.key)" @wheel="uiWheel(settings.key)" />
</template>
"#,
        )
        .expect("events should parse");
        let DeclarativeUiNode::Input { event_bindings, .. } = asset.root else {
            panic!("expected input node");
        };
        let kinds = event_bindings
            .iter()
            .map(|binding| binding.kind)
            .collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                DeclarativeEventKind::Input,
                DeclarativeEventKind::Change,
                DeclarativeEventKind::Scroll,
                DeclarativeEventKind::Wheel,
            ]
        );
    }

    #[test]
    fn event_binding_rejects_bare_action_id() {
        let error =
            parse_declarative_ui_asset(r#"<template><input @input="ui.input" /></template>"#)
                .expect_err("bare action id should be rejected");
        assert!(
            error
                .to_string()
                .contains("expected whitelisted function call")
        );
    }

    #[test]
    fn host_binding_is_rejected_and_ref_is_supported() {
        let error =
            parse_declarative_ui_asset(r#"<template><input :host="entry.host" /></template>"#)
                .expect_err(":host should be rejected");
        assert!(error.to_string().contains(":host"));

        let asset =
            parse_declarative_ui_asset(r#"<template><input :ref="entry.ref" /></template>"#)
                .expect(":ref should parse");
        let DeclarativeUiNode::Input { ref_binding, .. } = asset.root else {
            panic!("expected input node");
        };
        assert_eq!(
            ref_binding,
            Some(DeclarativeRefSource::Binding("entry.ref".to_string()))
        );
    }

    #[test]
    fn static_ref_parses_and_legacy_ref_is_rejected() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input ref="inventory.grid_shell" /></template>"#,
        )
        .expect("static ref should parse");
        let DeclarativeUiNode::Input { ref_binding, .. } = asset.root else {
            panic!("expected input node");
        };
        assert_eq!(
            ref_binding,
            Some(DeclarativeRefSource::Static(
                "inventory.grid_shell".to_string()
            ))
        );

        let error =
            parse_declarative_ui_asset(r#"<template><input :bevy-ref="entry.ref" /></template>"#)
                .expect_err("legacy bevy-ref should be rejected");
        assert!(error.to_string().contains("legacy bevy-ref syntax"));

        let error =
            parse_declarative_ui_asset(r#"<template><input :ref="entry.id + '.x'" /></template>"#)
                .expect_err("ref expression should be rejected");
        assert!(error.to_string().contains("expected binding path"));
    }

    #[test]
    fn input_supports_value_binding_and_v_model() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input :value="settings.label" v-model="draft.label" /></template>"#,
        )
        .expect("bindings should parse");
        let DeclarativeUiNode::Input {
            value_binding,
            model_binding,
            ..
        } = asset.root
        else {
            panic!("expected input node");
        };
        assert_eq!(value_binding.as_deref(), Some("settings.label"));
        assert_eq!(model_binding.as_deref(), Some("draft.label"));
    }

    #[test]
    fn input_supports_v_show() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input v-show="settings.visible" /></template>"#,
        )
        .expect("v-show should parse");
        let DeclarativeUiNode::Input { show_expr, .. } = asset.root else {
            panic!("expected input node");
        };
        assert_eq!(
            show_expr,
            Some(DeclarativeConditionExpr::Binding(
                "settings.visible".to_string()
            ))
        );
    }

    #[test]
    fn textarea_tag_parses_as_multiline_text_input() {
        let asset = parse_declarative_ui_asset(
            r#"<template><textarea rows="4" size="32" v-model="draft.body" /></template>"#,
        )
        .expect("textarea should parse");
        let DeclarativeUiNode::Input {
            input_type,
            rows,
            size_chars,
            model_binding,
            ..
        } = asset.root
        else {
            panic!("expected input-like textarea node");
        };
        assert_eq!(input_type, InputType::Textarea);
        assert_eq!(rows, Some(4));
        assert_eq!(size_chars, Some(32));
        assert_eq!(model_binding.as_deref(), Some("draft.body"));
    }

    #[test]
    fn checkbox_input_parses_checked_binding() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input type="checkbox" :checked="settings.enabled" /></template>"#,
        )
        .expect("checkbox should parse");
        let DeclarativeUiNode::Input {
            input_type,
            checked_binding,
            ..
        } = asset.root
        else {
            panic!("expected input node");
        };
        assert_eq!(input_type, InputType::Checkbox);
        assert_eq!(checked_binding.as_deref(), Some("settings.enabled"));
    }

    #[test]
    fn radio_input_parses_value_and_model_binding() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input type="radio" name="mode" value="easy" v-model="settings.mode" /></template>"#,
        )
        .expect("radio should parse");
        let DeclarativeUiNode::Input {
            input_type,
            name,
            value,
            model_binding,
            ..
        } = asset.root
        else {
            panic!("expected input node");
        };
        assert_eq!(input_type, InputType::Radio);
        assert_eq!(name, "mode");
        assert_eq!(value, "easy");
        assert_eq!(model_binding.as_deref(), Some("settings.mode"));
    }

    #[test]
    fn radio_input_requires_name() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="radio" value="easy" v-model="settings.mode" /></template>"#,
        )
        .expect_err("radio without name should fail");
        assert!(error.to_string().contains("radio input requires name"));
    }

    #[test]
    fn radio_input_requires_value() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="radio" name="mode" v-model="settings.mode" /></template>"#,
        )
        .expect_err("radio without value should fail");
        assert!(error.to_string().contains("radio input requires value"));
    }

    #[test]
    fn checked_conflicts_with_model_binding() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="checkbox" checked v-model="settings.enabled" /></template>"#,
        )
        .expect_err("checked with v-model should fail");
        let message = error.to_string();
        assert!(message.contains("checked"));
        assert!(message.contains("v-model"));
    }

    #[test]
    fn date_input_parses_static_value_and_bounds() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input type="date" name="dob" value="2024-01-15" min="2024-01-01" max="2024-12-31" /></template>"#,
        )
        .expect("date input should parse");
        let DeclarativeUiNode::DatePicker {
            name,
            value,
            min,
            max,
            ..
        } = asset.root
        else {
            panic!("expected date picker node");
        };
        assert_eq!(name, "dob");
        assert_eq!(value, "2024-01-15");
        assert_eq!(min.as_deref(), Some("2024-01-01"));
        assert_eq!(max.as_deref(), Some("2024-12-31"));
    }

    #[test]
    fn date_input_parses_value_binding_and_v_model() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input type="date" :value="form.dob" v-model="draft.dob" /></template>"#,
        )
        .expect("date bindings should parse");
        let DeclarativeUiNode::DatePicker {
            value_binding,
            model_binding,
            value,
            ..
        } = asset.root
        else {
            panic!("expected date picker node");
        };
        assert_eq!(value_binding.as_deref(), Some("form.dob"));
        assert_eq!(model_binding.as_deref(), Some("draft.dob"));
        assert!(value.is_empty());
    }

    #[test]
    fn time_input_parses_static_value_bounds_and_step() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input type="time" name="alarm" value="09:30" min="08:00" max="10:00" step="60" /></template>"#,
        )
        .expect("time input should parse");
        let DeclarativeUiNode::TimePicker {
            name,
            value,
            min,
            max,
            step,
            ..
        } = asset.root
        else {
            panic!("expected time picker node");
        };
        assert_eq!(name, "alarm");
        assert_eq!(value, "09:30");
        assert_eq!(min.as_deref(), Some("08:00"));
        assert_eq!(max.as_deref(), Some("10:00"));
        assert_eq!(step, Some(60.0));
    }

    #[test]
    fn datetime_local_is_rejected() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="datetime-local" name="meeting" /></template>"#,
        )
        .expect_err("datetime-local should be rejected in this phase");
        let message = error.to_string();
        assert!(message.contains("datetime-local"));
        assert!(message.contains("date") && message.contains("time"));
    }

    #[test]
    fn date_input_rejects_invalid_min() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="date" min="not-a-date" /></template>"#,
        )
        .expect_err("invalid date min should fail");
        assert!(error.to_string().contains("min"));
    }

    #[test]
    fn date_input_rejects_inverted_bounds() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="date" min="2024-12-31" max="2024-01-01" /></template>"#,
        )
        .expect_err("inverted date bounds should fail");
        assert!(error.to_string().contains("max"));
    }

    #[test]
    fn time_input_rejects_non_positive_step() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="time" step="0" /></template>"#,
        )
        .expect_err("zero step should fail");
        assert!(error.to_string().contains("step"));
    }

    #[test]
    fn picker_rejects_checked() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="date" checked /></template>"#,
        )
        .expect_err("checked on date should fail");
        assert!(error.to_string().contains("checked"));

        let error = parse_declarative_ui_asset(
            r#"<template><input type="time" :checked="form.enabled" /></template>"#,
        )
        .expect_err("checked binding on time should fail");
        assert!(error.to_string().contains("checked"));
    }

    #[test]
    fn picker_rejects_mustache_value() {
        let error = parse_declarative_ui_asset(
            r#"<template><input type="date" value="{{ form.dob }}" /></template>"#,
        )
        .expect_err("mustache value should fail");
        assert!(error.to_string().contains(":value"));
    }

    #[test]
    fn picker_parses_static_and_expression_disabled() {
        let asset = parse_declarative_ui_asset(
            r#"<template><input type="date" name="dob" disabled /></template>"#,
        )
        .expect("static disabled should parse");
        let DeclarativeUiNode::DatePicker {
            disabled,
            disabled_expr,
            ..
        } = asset.root
        else {
            panic!("expected date picker node");
        };
        assert!(disabled);
        assert!(disabled_expr.is_none());

        let asset = parse_declarative_ui_asset(
            r#"<template><input type="time" name="alarm" :disabled="form.locked" /></template>"#,
        )
        .expect("disabled expression should parse");
        let DeclarativeUiNode::TimePicker {
            disabled,
            disabled_expr,
            ..
        } = asset.root
        else {
            panic!("expected time picker node");
        };
        assert!(!disabled);
        assert!(disabled_expr.is_some());
    }
}

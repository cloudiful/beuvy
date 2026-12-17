use super::*;

pub(super) fn write_attributes(
    open: &JSXOpeningElement<'_>,
    tag: &str,
    placement: &Placement,
    scope: &Scope<'_>,
    out: &mut Markup,
) -> Result<(), Error> {
    let mut keys = std::collections::BTreeSet::new();
    let input_type = open
        .attributes
        .iter()
        .find_map(|attr| {
            let JSXAttributeItem::Attribute(attr) = attr else {
                return None;
            };
            if matches!(&attr.name, JSXAttributeName::Identifier(id) if id.name == "type")
                && let Some(JSXAttributeValue::StringLiteral(s)) = &attr.value
            {
                s.value.as_str()
            } else {
                None
            }
        })
        .unwrap_or("text");
    let numeric = tag == "input" && matches!(input_type, "number" | "range");
    let picker = tag == "input" && matches!(input_type, "date" | "time");
    let mut min = None;
    let mut max = None;
    for item in &open.attributes {
        let JSXAttributeItem::Attribute(attr) = item else {
            return Err(invalid!(item, "spread is not supported"));
        };
        let JSXAttributeName::Identifier(key) = &attr.name else {
            return Err(invalid!(attr, "expected a plain attribute"));
        };
        let key = key.name.as_str();
        if !keys.insert(key) {
            return Err(invalid!(attr, "duplicate attribute"));
        }
        let (key, value) = match &attr.value {
            _ if key == "key"
                && matches!(placement, Placement::Row | Placement::SelectOption(Some(_))) =>
            {
                continue;
            }
            Some(JSXAttributeValue::StringLiteral(s)) => {
                let value = s
                    .value
                    .as_str()
                    .ok_or_else(|| invalid!(s, "invalid string"))?;
                let name = match (tag, key) {
                    (_, "className") if tag != "option" => "class",
                    ("img", "alt" | "src") | ("input" | "textarea" | "select", "name") => key,
                    ("input" | "textarea", "placeholder")
                        if matches!(input_type, "text" | "password") =>
                    {
                        key
                    }
                    ("input", "min" | "max") if picker => key,
                    ("input", "value") if picker => {
                        if !value.is_empty() {
                            let valid = if input_type == "date" {
                                crate::DateValue::from_iso(value).is_ok()
                            } else {
                                crate::TimeValue::from_iso(value).is_ok()
                            };
                            if !valid {
                                return Err(invalid!(attr, "invalid ISO picker value"));
                            }
                        }
                        key
                    }
                    ("input" | "textarea" | "select" | "option", "value")
                        if !numeric && !value.contains("{{") =>
                    {
                        key
                    }
                    ("input", "type")
                        if numeric
                            || picker
                            || matches!(value, "text" | "password" | "checkbox" | "radio") =>
                    {
                        key
                    }
                    _ => return Err(invalid!(attr, "unsupported static attribute or value")),
                };
                (name, value.to_owned())
            }
            None if key == "disabled"
                && matches!(tag, "button" | "input" | "textarea" | "select" | "option")
                || tag == "input" && key == "checked" =>
            {
                (key, "true".to_owned())
            }
            Some(JSXAttributeValue::ExpressionContainer(c)) => match (tag, key) {
                (_, "className") if tag != "option" => {
                    let JSXExpression::ConditionalExpression(condition) = &c.expression else {
                        return Err(invalid!(c, "expected a conditional className"));
                    };
                    let path = scope.resolve(&condition.test)?;
                    let (Expression::StringLiteral(yes), Expression::StringLiteral(no)) =
                        (&condition.consequent, &condition.alternate)
                    else {
                        return Err(invalid!(c, "className branches must be string literals"));
                    };
                    let classes = |literal: &oxc_ast::ast::StringLiteral<'_>| {
                        literal
                            .value
                            .as_str()
                            .filter(|s| !s.contains(['\'', '\\', '\n', '\r']))
                            .map(str::to_owned)
                            .ok_or_else(|| invalid!(c, "invalid conditional class name"))
                    };
                    (
                        "v-bind-class",
                        format!("{path} ? '{}' : '{}'", classes(yes)?, classes(no)?),
                    )
                }
                ("button", "onClick") => ("v-on-click", action(&c.expression, scope)?),
                ("input" | "textarea", "onInput") if !picker => {
                    ("v-on-input", action(&c.expression, scope)?)
                }
                ("input", "min" | "max" | "step" | "value")
                    if numeric || (input_type == "time" && key == "step") =>
                {
                    if key == "value"
                        && !matches!(
                            c.expression,
                            JSXExpression::NumericLiteral(_) | JSXExpression::UnaryExpression(_)
                        )
                    {
                        ("v-bind-value", bound_value(c, scope)?)
                    } else {
                        let number = match &c.expression {
                            JSXExpression::NumericLiteral(n) => n.value,
                            JSXExpression::UnaryExpression(unary)
                                if unary.operator.as_str() == "-" =>
                            {
                                let Expression::NumericLiteral(n) = &unary.argument else {
                                    return Err(invalid!(c, "expected a numeric literal"));
                                };
                                -n.value
                            }
                            _ => return Err(invalid!(c, "expected a numeric literal")),
                        } as f32;
                        if !number.is_finite() || (key == "step" && number <= 0.0) {
                            return Err(invalid!(c, "expected a finite number and positive step"));
                        }
                        match key {
                            "min" => min = Some(number),
                            "max" => max = Some(number),
                            "step"
                                if picker
                                    && crate::TimeStep::new((number * 1000.0).round() as u32)
                                        .is_err() =>
                            {
                                return Err(invalid!(c, "unsupported time step in seconds"));
                            }
                            _ => (),
                        }
                        (key, number.to_string())
                    }
                }
                ("input" | "textarea" | "select", "onChange") => {
                    ("v-on-change", action(&c.expression, scope)?)
                }
                ("button" | "input" | "textarea" | "select" | "option", "disabled") => {
                    ("v-bind-disabled", bound_value(c, scope)?)
                }
                ("input", "checked") => ("v-bind-checked", bound_value(c, scope)?),
                ("input" | "textarea" | "select" | "option", "value") => {
                    ("v-bind-value", bound_value(c, scope)?)
                }
                ("textarea", "rows") | ("th" | "td", "colSpan") | ("input", "size")
                    if tag != "input" || matches!(input_type, "text" | "password") =>
                {
                    let JSXExpression::NumericLiteral(n) = &c.expression else {
                        return Err(invalid!(c, "expected a positive integer literal"));
                    };
                    if n.value < 1.0 || n.value.fract() != 0.0 {
                        return Err(invalid!(n, "expected a positive integer literal"));
                    }
                    let name = if key == "colSpan" { "colspan" } else { key };
                    (name, n.value.to_string())
                }
                ("img", "src") => ("v-bind-src", bound_value(c, scope)?),
                ("img", "alt") => ("v-bind-alt", bound_value(c, scope)?),
                _ => return Err(invalid!(attr, "unsupported bound attribute")),
            },
            _ => return Err(invalid!(attr, "unsupported attribute or value")),
        };
        out.attr(key, value)?;
    }
    if tag == "input" {
        if input_type == "checkbox" && keys.contains("value") {
            return Err(invalid!(open, "use checked instead of value on a checkbox"));
        }
        if keys.contains("checked") && !matches!(input_type, "checkbox" | "radio") {
            return Err(invalid!(open, "checked requires a checkbox or radio"));
        }
        if input_type == "range" {
            min.get_or_insert(0.0);
            max.get_or_insert(1.0);
        }
        if let (Some(min), Some(max)) = (min, max)
            && min > max
        {
            return Err(invalid!(open, "min cannot exceed max"));
        }
    }
    Ok(())
}

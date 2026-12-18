use super::*;

pub(super) fn slot(
    node: &JSXElement<'_>,
    scope: &Scope<'_>,
    out: &mut Markup,
) -> Result<(), Error> {
    let open = &node.opening_element;
    if open.type_arguments.is_some() || open.attributes.len() != 1 {
        return Err(invalid!(open, "expected a named native slot"));
    }
    let JSXAttributeItem::Attribute(attr) = &open.attributes[0] else {
        return Err(invalid!(open, "expected a slot name"));
    };
    if !matches!(&attr.name, JSXAttributeName::Identifier(id) if id.name == "name") {
        return Err(invalid!(attr, "expected a slot name"));
    }
    let Some(JSXAttributeValue::StringLiteral(name)) = &attr.value else {
        return Err(invalid!(attr, "expected a static slot name"));
    };
    out.open("slot", open.span.start)?;
    out.attr(
        "name",
        name.value
            .as_str()
            .ok_or_else(|| invalid!(name, "invalid slot name"))?
            .to_owned(),
    )?;
    children(node, "slot", true, scope, out)
}

pub(super) fn lower(
    node: &JSXElement<'_>,
    name: &str,
    placement: Placement,
    scope: &Scope<'_>,
    out: &mut Markup,
) -> Result<(), Error> {
    let open = &node.opening_element;
    if open.type_arguments.is_some() {
        return Err(invalid!(
            node,
            "native components cannot have type arguments"
        ));
    }
    out.open(name, open.span.start)?;
    if let Placement::Conditional(path) = &placement {
        out.attr("v-if", path.clone())?;
    }
    let mut keys = std::collections::BTreeSet::new();
    for item in &open.attributes {
        let JSXAttributeItem::Attribute(attr) = item else {
            return Err(invalid!(item, "spread is not supported"));
        };
        let JSXAttributeName::Identifier(id) = &attr.name else {
            return Err(invalid!(attr, "expected a prop name"));
        };
        let key = id.name.as_str();
        if !keys.insert(key) || !super::super::is_identifier(key) || key == "class" {
            return Err(invalid!(attr, "invalid or duplicate prop"));
        }
        if key == "key" && matches!(placement, Placement::Row) {
            continue;
        }
        if let Some(event) = key
            .strip_prefix("on")
            .filter(|s| s.starts_with(|c: char| c.is_ascii_uppercase()))
        {
            let Some(JSXAttributeValue::ExpressionContainer(handler)) = &attr.value else {
                return Err(invalid!(attr, "expected a native action handler"));
            };
            let name = format!("v-on-{}{}", event[..1].to_ascii_lowercase(), &event[1..]);
            out.attr(&name, action(&handler.expression, scope)?)?;
            continue;
        }
        let bound = format!("v-bind-{key}");
        match &attr.value {
            Some(JSXAttributeValue::StringLiteral(s)) => out.attr(
                if key == "className" { "class" } else { key },
                s.value
                    .as_str()
                    .ok_or_else(|| invalid!(s, "invalid string"))?
                    .to_owned(),
            )?,
            Some(JSXAttributeValue::ExpressionContainer(c)) if key == "className" => {
                out.attr("v-bind-class", attributes::conditional_class(c, scope)?)?
            }
            _ if key == "className" => return Err(invalid!(attr, "expected a className")),
            None => out.attr(&bound, "true".into())?,
            Some(JSXAttributeValue::ExpressionContainer(c)) => {
                let expr = c
                    .expression
                    .as_expression()
                    .ok_or_else(|| invalid!(c, "expected a prop expression"))?;
                match expr {
                    Expression::BooleanLiteral(b) => out.attr(&bound, b.value.to_string())?,
                    Expression::NumericLiteral(n) => out.attr(&bound, n.value.to_string())?,
                    Expression::StringLiteral(s) => out.attr(
                        key,
                        s.value
                            .as_str()
                            .ok_or_else(|| invalid!(s, "invalid string"))?
                            .to_owned(),
                    )?,
                    _ => out.attr(&bound, scope.resolve(expr)?)?,
                }
            }
            _ => return Err(invalid!(attr, "unsupported native prop")),
        }
    }
    children(node, name, true, scope, out)
}

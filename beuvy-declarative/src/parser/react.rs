use super::{SourceNode, build_asset, is_identifier_path, source::Element};
use crate::{DeclarativeUiAsset, DeclarativeUiAssetLoadError as Error};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::{ParseOptions, Parser};
use oxc_span::{GetSpan, SourceType};

macro_rules! invalid {
    ($node:expr, $message:literal) => {
        Error::InvalidDsl(format!("TSX byte {}: {}", ($node).span().start, $message))
    };
}

mod attributes;
mod component;
mod imports;
mod markup;
mod native;
use component::Scope;
pub(crate) use imports::load_tsx;
use markup::Markup;

const MAX_TSX_BYTES: usize = 4 * 1024 * 1024;

pub fn parse_react_ui_asset(source: &str) -> Result<DeclarativeUiAsset, Error> {
    crate::NativeRegistry::default().parse_tsx(source)
}

impl crate::NativeRegistry {
    pub fn parse_tsx(&self, source: &str) -> Result<DeclarativeUiAsset, Error> {
        if source.len() > MAX_TSX_BYTES {
            return Err(Error::InvalidDsl("oversized TSX page".into()));
        }
        let allocator = Allocator::default();
        let program = imports::parse(&allocator, source)?;
        finish(component::lower(&program)?, self)
    }
}

fn finish(markup: Markup, registry: &crate::NativeRegistry) -> Result<DeclarativeUiAsset, Error> {
    build_asset(SourceNode::Tsx(markup.root(), registry), Default::default())
}

fn binding(expr: &Expression<'_>) -> Result<String, Error> {
    let mut path = String::new();
    let mut properties = Vec::new();
    let mut current = expr;
    while let Expression::StaticMemberExpression(member) = current {
        if member.optional {
            return Err(invalid!(member, "optional chaining is not supported"));
        }
        properties.push(member.property.name.as_str());
        current = &member.object;
    }
    let Expression::Identifier(id) = current else {
        return Err(invalid!(expr, "expected a Rust binding path"));
    };
    path.push_str(id.name.as_str());
    for key in properties.into_iter().rev() {
        path.push('.');
        path.push_str(key);
    }
    if !is_identifier_path(&path)
        || matches!(path.as_str(), "true" | "false" | "null" | "undefined")
    {
        return Err(invalid!(expr, "invalid binding path"));
    }
    Ok(path)
}

fn action(expr: &JSXExpression<'_>, scope: &Scope<'_>) -> Result<String, Error> {
    let JSXExpression::ArrowFunctionExpression(handler) = expr else {
        return Err(invalid!(expr, "expected () => registeredAction(binding)"));
    };
    let ArrowFunctionBody::CallExpression(call) = &handler.body else {
        return Err(invalid!(handler, "expected a single Rust action call"));
    };
    let Expression::Identifier(name) = &call.callee else {
        return Err(invalid!(call, "expected a registered action name"));
    };
    if handler.r#async
        || handler.type_parameters.is_some()
        || handler.return_type.is_some()
        || !handler.params.items.is_empty()
        || handler.params.rest.is_some()
        || call.optional
        || call.type_arguments.is_some()
        || !super::is_identifier(name.name.as_str())
    {
        return Err(invalid!(
            handler,
            "expected () => registeredAction(binding)"
        ));
    }
    let mut result = format!("{}(", name.name);
    for (index, arg) in call.arguments.iter().enumerate() {
        let path = scope.resolve(
            arg.as_expression()
                .ok_or_else(|| invalid!(arg, "spread is not supported"))?,
        )?;
        if result.len() + path.len() > MAX_TSX_BYTES {
            return Err(invalid!(arg, "oversized action arguments"));
        }
        if index != 0 {
            result.push(',');
        }
        result.push_str(&path);
    }
    result.push(')');
    Ok(result)
}

fn alias<'a>(param: &'a FormalParameter<'_>) -> Result<&'a str, Error> {
    let BindingPattern::BindingIdentifier(id) = &param.pattern else {
        return Err(invalid!(
            param,
            "expected a map alias, not a destructuring pattern"
        ));
    };
    if param.optional
        || param.initializer.is_some()
        || param.type_annotation.is_some()
        || !param.decorators.is_empty()
        || param.accessibility.is_some()
        || param.readonly
        || param.r#override
        || !super::is_identifier(&id.name)
        || matches!(id.name.as_str(), "props" | "undefined")
    {
        return Err(invalid!(param, "expected a plain map alias"));
    }
    Ok(id.name.as_str())
}

fn map_items(
    call: &CallExpression<'_>,
    parent: &str,
    scope: &Scope<'_>,
    out: &mut Markup,
) -> Result<(), Error> {
    let Expression::StaticMemberExpression(method) = &call.callee else {
        return Err(invalid!(call, "only binding.map(...) may create elements"));
    };
    if method.property.name != "map"
        || method.optional
        || call.optional
        || call.type_arguments.is_some()
    {
        return Err(invalid!(call, "expected binding.map(...)"));
    }
    if !scope.is_page() {
        return Err(invalid!(call, "map is only supported in the page"));
    }
    let source = binding(&method.object)?;
    let [Argument::ArrowFunctionExpression(callback)] = call.arguments.as_slice() else {
        return Err(invalid!(call, "expected a single map arrow function"));
    };
    if callback.r#async
        || callback.type_parameters.is_some()
        || callback.return_type.is_some()
        || callback.params.rest.is_some()
    {
        return Err(invalid!(callback, "expected a synchronous map callback"));
    }
    let (item, index) = match callback.params.items.as_slice() {
        [item] => (alias(item)?, None),
        [item, index] => (alias(item)?, Some(alias(index)?)),
        _ => return Err(invalid!(callback, "expected item or (item, index)")),
    };
    if index == Some(item) {
        return Err(invalid!(callback, "map aliases must be distinct"));
    }
    let ArrowFunctionBody::JSXElement(row) = &callback.body else {
        return Err(invalid!(
            callback,
            "map must directly return one JSX element"
        ));
    };
    let aliases = index.map_or_else(|| item.to_owned(), |i| format!("({item}, {i})"));
    let repeat = format!("{aliases} in {source}");
    let mut key = None;
    for attr in &row.opening_element.attributes {
        if let JSXAttributeItem::Attribute(attr) = attr
            && let JSXAttributeName::Identifier(name) = &attr.name
            && name.name == "key"
        {
            let Some(JSXAttributeValue::ExpressionContainer(value)) = &attr.value else {
                return Err(invalid!(attr, "expected key={item.id} or key={index}"));
            };
            key = Some(bound_value(value, scope)?);
        }
    }
    let key = key.ok_or_else(|| invalid!(row, "map requires a key on the returned element"))?;
    if key.split('.').next() != Some(item) && Some(key.as_str()) != index {
        return Err(invalid!(
            row,
            "key must reference the current item or index"
        ));
    }
    if parent == "select" {
        element(
            row,
            Placement::SelectOption(Some((repeat, key))),
            scope,
            out,
        )?;
    } else {
        out.open("template", call.span.start)?;
        out.attr("v-for", repeat)?;
        out.attr("v-bind-key", key)?;
        element(row, Placement::Row, scope, out)?;
        out.close();
    }
    Ok(())
}

fn bound_value(value: &JSXExpressionContainer<'_>, scope: &Scope<'_>) -> Result<String, Error> {
    scope.resolve(
        value
            .expression
            .as_expression()
            .ok_or_else(|| invalid!(value, "missing binding"))?,
    )
}

enum Placement {
    Plain,
    Conditional(String),
    Row,
    SelectOption(Option<(String, String)>),
}

fn element(
    node: &JSXElement<'_>,
    placement: Placement,
    scope: &Scope<'_>,
    out: &mut Markup,
) -> Result<(), Error> {
    let open = &node.opening_element;
    if matches!(placement, Placement::SelectOption(_))
        && !matches!(&open.name, JSXElementName::Identifier(id) if id.name == "option")
    {
        return Err(invalid!(open, "select only accepts option elements"));
    }
    if let JSXElementName::IdentifierReference(id) = &open.name {
        return scope.expand(node, id.name.as_str(), placement, out);
    }
    let JSXElementName::Identifier(id) = &open.name else {
        return Err(invalid!(open, "only built-in elements are supported"));
    };
    let tag = id.name.as_str();
    let container = matches!(
        tag,
        "div"
            | "main"
            | "header"
            | "section"
            | "footer"
            | "ul"
            | "li"
            | "table"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "th"
            | "td"
            | "caption"
    );
    if open.type_arguments.is_some()
        || !(container
            || matches!(
                tag,
                "span"
                    | "p"
                    | "h1"
                    | "button"
                    | "text"
                    | "img"
                    | "input"
                    | "textarea"
                    | "select"
                    | "option"
            ))
    {
        return Err(invalid!(open, "unsupported TSX element"));
    }
    let tag = if tag == "text" { "span" } else { tag };
    out.open(tag, open.span.start)?;
    if let Placement::Conditional(path) = &placement {
        out.attr("v-if", path.clone())?;
    }
    if let Placement::SelectOption(Some((repeat, key))) = &placement {
        out.attr("v-for", repeat.clone())?;
        out.attr("v-bind-key", key.clone())?;
    }
    attributes::write_attributes(open, tag, &placement, scope, out)?;
    children(node, tag, container, scope, out)
}

fn children(
    node: &JSXElement<'_>,
    tag: &str,
    container: bool,
    scope: &Scope<'_>,
    out: &mut Markup,
) -> Result<(), Error> {
    for child in &node.children {
        if matches!(tag, "img" | "input" | "textarea") {
            return Err(invalid!(
                child,
                "images and input fields cannot have children"
            ));
        }
        if tag == "select" {
            match child {
                JSXChild::Text(t) if t.value.trim().is_empty() => (),
                JSXChild::Element(option) => {
                    element(option, Placement::SelectOption(None), scope, out)?
                }
                JSXChild::ExpressionContainer(c) => {
                    let JSXExpression::CallExpression(call) = &c.expression else {
                        return Err(invalid!(c, "expected a mapped list of options"));
                    };
                    map_items(call, tag, scope, out)?;
                }
                _ => {
                    return Err(invalid!(
                        child,
                        "expected an option or a mapped list of options"
                    ));
                }
            }
            continue;
        }
        match child {
            JSXChild::Text(text) => {
                if text.value.contains(['{', '}']) {
                    return Err(invalid!(text, "unexpected brace"));
                }
                out.text(&text.value)?;
            }
            JSXChild::Element(child)
                if tag.starts_with(|c: char| c.is_ascii_uppercase())
                    && matches!(&child.opening_element.name, JSXElementName::Identifier(id) if id.name == "slot") =>
            {
                native::slot(child, scope, out)?
            }
            JSXChild::Element(child) if container => element(child, Placement::Plain, scope, out)?,
            JSXChild::ExpressionContainer(c) => {
                let expr = c
                    .expression
                    .as_expression()
                    .ok_or_else(|| invalid!(c, "empty expression"))?;
                if let Expression::LogicalExpression(logical) = expr
                    && container
                    && logical.operator.is_and()
                    && let Expression::JSXElement(child) = &logical.right
                {
                    element(
                        child,
                        Placement::Conditional(scope.resolve(&logical.left)?),
                        scope,
                        out,
                    )?;
                } else if let Expression::CallExpression(call) = expr
                    && container
                {
                    map_items(call, tag, scope, out)?;
                } else {
                    out.text(&format!("{{{{ {} }}}}", scope.resolve(expr)?))?;
                }
            }
            _ => {
                return Err(invalid!(
                    child,
                    "unsupported child; nest elements inside a container"
                ));
            }
        }
    }
    out.close();
    Ok(())
}

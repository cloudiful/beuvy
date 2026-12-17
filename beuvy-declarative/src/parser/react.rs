use super::{Document, build_asset, is_identifier_path};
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

pub fn parse_react_ui_asset(source: &str) -> Result<DeclarativeUiAsset, Error> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::tsx())
        .with_options(ParseOptions {
            preserve_parens: false,
            ..Default::default()
        })
        .parse();
    if let Some(error) = parsed.diagnostics.first() {
        return Err(Error::InvalidDsl(format!("TSX: {error}")));
    }
    let program = parsed.program;
    if program.hashbang.is_some() || !program.directives.is_empty() {
        return Err(invalid!(&program, "directives are not supported"));
    }
    let expression = match program.body.as_slice() {
        [Statement::ExpressionStatement(statement)] => &statement.expression,
        [Statement::ExportDefaultDeclaration(export)] => {
            let ExportDefaultDeclarationKind::FunctionDeclaration(function) = &export.declaration
            else {
                return Err(invalid!(export, "expected a default function"));
            };
            if function.r#async
                || function.generator
                || function.declare
                || function.this_param.is_some()
                || function.type_parameters.is_some()
                || function.return_type.is_some()
                || !function.params.items.is_empty()
                || function.params.rest.is_some()
            {
                return Err(invalid!(
                    function,
                    "expected a synchronous component without parameters"
                ));
            }
            let Some(body) = &function.body else {
                return Err(invalid!(function, "missing component body"));
            };
            let [Statement::ReturnStatement(ret)] = body.statements.as_slice() else {
                return Err(invalid!(
                    body,
                    "only a single JSX return is supported; keep logic in Rust"
                ));
            };
            if !body.directives.is_empty() {
                return Err(invalid!(body, "directives are not supported"));
            }
            ret.argument
                .as_ref()
                .ok_or_else(|| invalid!(ret, "missing JSX element"))?
        }
        _ => {
            return Err(invalid!(
                &program,
                "expected one JSX element or default function"
            ));
        }
    };
    let Expression::JSXElement(root) = expression else {
        return Err(invalid!(expression, "expected one JSX element"));
    };
    let mut markup = String::new();
    element(root, Placement::Plain, &mut markup)?;
    let document = Document::parse(&markup)?;
    build_asset(document.root_element(), Default::default())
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

fn action(expr: &JSXExpression<'_>) -> Result<String, Error> {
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
    let args = call
        .arguments
        .iter()
        .map(|arg| {
            binding(
                arg.as_expression()
                    .ok_or_else(|| invalid!(arg, "spread is not supported"))?,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(format!("{}({})", name.name, args.join(",")))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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

fn map_items(call: &CallExpression<'_>, out: &mut String) -> Result<(), Error> {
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
    out.push_str(&format!("<template v-for=\"{aliases} in {source}\""));
    let mut key = None;
    for attr in &row.opening_element.attributes {
        if let JSXAttributeItem::Attribute(attr) = attr
            && let JSXAttributeName::Identifier(name) = &attr.name
            && name.name == "key"
        {
            let Some(JSXAttributeValue::ExpressionContainer(value)) = &attr.value else {
                return Err(invalid!(attr, "expected key={item.id} or key={index}"));
            };
            key = Some(bound_value(value)?);
        }
    }
    let key = key.ok_or_else(|| invalid!(row, "map requires a key on the returned element"))?;
    if key.split('.').next() != Some(item) && Some(key.as_str()) != index {
        return Err(invalid!(
            row,
            "key must reference the current item or index"
        ));
    }
    out.push_str(&format!(" v-bind-key=\"{key}\">"));
    element(row, Placement::Row, out)?;
    out.push_str("</template>");
    Ok(())
}

fn bound_value(value: &JSXExpressionContainer<'_>) -> Result<String, Error> {
    binding(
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
}

fn element(node: &JSXElement<'_>, placement: Placement, out: &mut String) -> Result<(), Error> {
    let open = &node.opening_element;
    let JSXElementName::Identifier(id) = &open.name else {
        return Err(invalid!(open, "only built-in elements are supported"));
    };
    let tag = id.name.as_str();
    if open.type_arguments.is_some()
        || !matches!(
            tag,
            "div" | "span" | "p" | "button" | "text" | "img" | "input"
        )
    {
        return Err(invalid!(open, "unsupported TSX element"));
    }
    let tag = if tag == "text" { "span" } else { tag };
    out.push_str(&format!("<{tag}"));
    if let Placement::Conditional(path) = &placement {
        out.push_str(&format!(" v-if=\"{path}\""));
    }
    let mut keys = std::collections::BTreeSet::new();
    for item in &open.attributes {
        let JSXAttributeItem::Attribute(attr) = item else {
            return Err(invalid!(item, "spread is not supported"));
        };
        let JSXAttributeName::Identifier(key) = &attr.name else {
            return Err(invalid!(attr, "expected a plain attribute"));
        };
        if !keys.insert(key.name.as_str()) {
            return Err(invalid!(key, "duplicate attribute"));
        }
        let key = key.name.as_str();
        let (key, value) = match &attr.value {
            _ if key == "key" && matches!(placement, Placement::Row) => continue,
            Some(JSXAttributeValue::StringLiteral(s)) => {
                let value = s
                    .value
                    .as_str()
                    .ok_or_else(|| invalid!(s, "invalid string"))?;
                let name = match (tag, key) {
                    (_, "className") => "class",
                    ("img", "alt" | "src") | ("input", "name" | "placeholder" | "value") => key,
                    ("input", "type") if value == "text" => key,
                    _ => return Err(invalid!(attr, "unsupported static attribute or value")),
                };
                (name, value.to_owned())
            }
            None if key == "disabled" && matches!(tag, "button" | "input") => {
                (key, "true".to_owned())
            }
            Some(JSXAttributeValue::ExpressionContainer(c)) => match (tag, key) {
                ("button", "onClick") => ("v-on-click", action(&c.expression)?),
                ("input", "onInput") => ("v-on-input", action(&c.expression)?),
                ("input", "onChange") => ("v-on-change", action(&c.expression)?),
                ("button" | "input", "disabled") => ("v-bind-disabled", bound_value(c)?),
                ("input", "value") => ("v-bind-value", bound_value(c)?),
                ("img", "src") => ("v-bind-src", bound_value(c)?),
                ("img", "alt") => ("v-bind-alt", bound_value(c)?),
                _ => return Err(invalid!(attr, "unsupported bound attribute")),
            },
            _ => return Err(invalid!(attr, "unsupported attribute or value")),
        };
        out.push_str(&format!(" {key}=\"{}\"", escape(&value)));
    }
    out.push('>');
    for child in &node.children {
        if matches!(tag, "img" | "input") {
            return Err(invalid!(child, "images and inputs cannot have children"));
        }
        match child {
            JSXChild::Text(text) => {
                if text.value.contains(['{', '}']) {
                    return Err(invalid!(text, "unexpected brace"));
                }
                out.push_str(&escape(&text.value));
            }
            JSXChild::Element(child) if tag == "div" => element(child, Placement::Plain, out)?,
            JSXChild::ExpressionContainer(c) => {
                let expr = c
                    .expression
                    .as_expression()
                    .ok_or_else(|| invalid!(c, "empty expression"))?;
                if let Expression::LogicalExpression(logical) = expr
                    && tag == "div"
                    && logical.operator.is_and()
                    && let Expression::JSXElement(child) = &logical.right
                {
                    element(child, Placement::Conditional(binding(&logical.left)?), out)?;
                } else if let Expression::CallExpression(call) = expr
                    && tag == "div"
                {
                    map_items(call, out)?;
                } else {
                    out.push_str(&format!("{{{{ {} }}}}", binding(expr)?));
                }
            }
            _ => {
                return Err(invalid!(
                    child,
                    "unsupported child; nest elements inside div"
                ));
            }
        }
    }
    out.push_str(&format!("</{tag}>"));
    Ok(())
}

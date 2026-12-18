use super::*;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

struct Component<'a> {
    root: &'a JSXElement<'a>,
    fields: BTreeSet<&'a str>,
    used: Cell<bool>,
    exported: bool,
}

type Module<'a> = BTreeMap<&'a str, Component<'a>>;

pub(super) struct Scope<'a> {
    modules: &'a [Module<'a>],
    imports: &'a [imports::Bindings],
    module: usize,
    props: Option<BTreeMap<String, String>>,
    depth: usize,
    expansions: &'a Cell<usize>,
}

pub(super) fn lower(program: &Program<'_>) -> Result<Markup, Error> {
    lower_modules(std::slice::from_ref(program), &[imports::Bindings::new()])
}

pub(super) fn lower_modules(
    programs: &[Program<'_>],
    imports: &[imports::Bindings],
) -> Result<Markup, Error> {
    let mut modules = Vec::new();
    let mut root = None;
    let mut page_name = None;
    for (index, program) in programs.iter().enumerate() {
        let mut components = Module::new();
        for statement in &program.body {
            match statement {
                Statement::ImportDeclaration(import) => {
                    if imports[index].is_empty() {
                        return Err(invalid!(
                            import,
                            "TSX imports require the Bevy asset loader"
                        ));
                    }
                }
                Statement::ExpressionStatement(expr) if index == 0 && program.body.len() == 1 => {
                    let Expression::JSXElement(element) = &expr.expression else {
                        return Err(invalid!(expr, "expected a JSX element"));
                    };
                    root = Some(element.as_ref());
                }
                Statement::ExportDefaultDeclaration(export) if index == 0 && root.is_none() => {
                    let ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                        &export.declaration
                    else {
                        return Err(invalid!(export, "expected a default function"));
                    };
                    if !function.params.items.is_empty() {
                        return Err(invalid!(function, "the page must not take parameters"));
                    }
                    page_name = function.id.as_ref().map(|id| id.name.as_str());
                    root = Some(body(function)?);
                }
                Statement::FunctionDeclaration(_) | Statement::ExportDeclaration(_) => {
                    let (function, exported) = match statement {
                        Statement::FunctionDeclaration(f) => (f, false),
                        Statement::ExportDeclaration(export) if index != 0 => {
                            let Declaration::FunctionDeclaration(f) = &export.declaration else {
                                return Err(invalid!(
                                    export,
                                    "expected an exported component function"
                                ));
                            };
                            (f, true)
                        }
                        _ => {
                            return Err(invalid!(
                                statement,
                                "only component modules may export named functions"
                            ));
                        }
                    };
                    let Some(id) = &function.id else {
                        return Err(invalid!(function, "missing component name"));
                    };
                    let name = id.name.as_str();
                    if !name.starts_with(|c: char| c.is_ascii_uppercase())
                        || !super::super::is_identifier(name)
                        || imports[index].contains_key(name)
                        || components.contains_key(name)
                    {
                        return Err(invalid!(id, "expected a unique PascalCase component name"));
                    }
                    components.insert(
                        name,
                        Component {
                            root: body(function)?,
                            fields: fields(function)?,
                            exported,
                            used: Cell::new(false),
                        },
                    );
                }
                _ => {
                    return Err(invalid!(
                        statement,
                        "only local components and one default page are supported"
                    ));
                }
            }
        }
        modules.push(components);
    }
    let root = root.ok_or_else(|| invalid!(programs[0], "missing default page"))?;
    if page_name.is_some_and(|name| modules[0].contains_key(name) || imports[0].contains_key(name))
    {
        return Err(invalid!(root, "duplicate page name"));
    }
    for bindings in imports {
        for (name, &target) in bindings {
            if !modules[target]
                .get(name.as_str())
                .is_some_and(|c| c.exported)
            {
                return Err(Error::InvalidDsl(format!(
                    "missing TSX component export: {name}"
                )));
            }
        }
    }
    let scope = Scope {
        modules: &modules,
        imports,
        module: 0,
        props: None,
        depth: 0,
        expansions: &Cell::new(0),
    };
    let mut markup = Markup::default();
    element(root, Placement::Plain, &scope, &mut markup)?;
    if let Some(unused) = modules[0].values().find(|c| !c.used.get()) {
        return Err(invalid!(unused.root, "unused local component"));
    }
    Ok(markup)
}

fn body<'a>(function: &'a Function<'a>) -> Result<&'a JSXElement<'a>, Error> {
    if function.r#async
        || function.generator
        || function.declare
        || function.this_param.is_some()
        || function.type_parameters.is_some()
        || function.return_type.is_some()
        || function.params.rest.is_some()
    {
        return Err(invalid!(
            function,
            "expected a synchronous component function"
        ));
    }
    let Some(body) = &function.body else {
        return Err(invalid!(function, "missing component body"));
    };
    if !body.directives.is_empty() {
        return Err(invalid!(body, "directives are not supported"));
    }
    let [Statement::ReturnStatement(ret)] = body.statements.as_slice() else {
        return Err(invalid!(
            body,
            "only a single JSX return is supported; keep logic in Rust"
        ));
    };
    let Some(Expression::JSXElement(element)) = &ret.argument else {
        return Err(invalid!(ret, "expected one JSX element"));
    };
    Ok(element)
}

fn fields<'a>(function: &'a Function<'a>) -> Result<BTreeSet<&'a str>, Error> {
    let mut fields = BTreeSet::new();
    if function.params.items.is_empty() {
        return Ok(fields);
    }
    let [param] = function.params.items.as_slice() else {
        return Err(invalid!(function, "expected one props parameter"));
    };
    if !matches!(&param.pattern, BindingPattern::BindingIdentifier(id) if id.name == "props")
        || param.optional
        || param.initializer.is_some()
        || !param.decorators.is_empty()
        || param.accessibility.is_some()
        || param.readonly
        || param.r#override
    {
        return Err(invalid!(param, "expected props: { name: string }"));
    }
    let Some(TSType::TSTypeLiteral(ty)) =
        param.type_annotation.as_ref().map(|a| &a.type_annotation)
    else {
        return Err(invalid!(param, "expected an inline props type"));
    };
    for field in &ty.members {
        let TSSignature::TSPropertySignature(prop) = field else {
            return Err(invalid!(field, "expected a prop field"));
        };
        let PropertyKey::StaticIdentifier(id) = &prop.key else {
            return Err(invalid!(prop, "expected a prop identifier"));
        };
        let name = id.name.as_str();
        if prop.optional
            || !super::super::is_identifier(name)
            || matches!(name, "key" | "children")
            || !fields.insert(name)
            || !matches!(
                prop.type_annotation.as_ref().map(|a| &a.type_annotation),
                Some(
                    TSType::TSStringKeyword(_)
                        | TSType::TSBooleanKeyword(_)
                        | TSType::TSNumberKeyword(_)
                )
            )
        {
            return Err(invalid!(
                prop,
                "expected unique required string, number or boolean props"
            ));
        }
    }
    Ok(fields)
}

impl Scope<'_> {
    pub(super) fn is_page(&self) -> bool {
        self.props.is_none()
    }

    pub(super) fn resolve(&self, expr: &Expression<'_>) -> Result<String, Error> {
        let path = binding(expr)?;
        let Some(props) = &self.props else {
            return Ok(path);
        };
        path.strip_prefix("props.")
            .and_then(|key| props.get(key))
            .cloned()
            .ok_or_else(|| invalid!(expr, "local components may only read declared props"))
    }

    pub(super) fn expand(
        &self,
        node: &JSXElement<'_>,
        name: &str,
        placement: Placement,
        out: &mut Markup,
    ) -> Result<(), Error> {
        let module = self.imports[self.module]
            .get(name)
            .copied()
            .unwrap_or(self.module);
        let Some(component) = self.modules[module].get(name) else {
            if self.imports[self.module].contains_key(name) {
                return Err(invalid!(node, "unknown local component"));
            }
            return super::native::lower(node, name, placement, self, out);
        };
        if self.depth >= 16 || self.expansions.get() >= 4096 {
            return Err(invalid!(node, "recursive or oversized component expansion"));
        }
        if node.opening_element.type_arguments.is_some() || !node.children.is_empty() {
            return Err(invalid!(
                node,
                "component children and type arguments are not supported"
            ));
        }
        let mut props = BTreeMap::new();
        let mut has_key = false;
        for item in &node.opening_element.attributes {
            let JSXAttributeItem::Attribute(attr) = item else {
                return Err(invalid!(item, "spread is not supported"));
            };
            let JSXAttributeName::Identifier(id) = &attr.name else {
                return Err(invalid!(attr, "expected a prop name"));
            };
            let key = id.name.as_str();
            if key == "key" && matches!(placement, Placement::Row) && !has_key {
                has_key = true;
                continue;
            }
            let Some(JSXAttributeValue::ExpressionContainer(value)) = &attr.value else {
                return Err(invalid!(attr, "props must be binding paths"));
            };
            if !component.fields.contains(key) || props.contains_key(key) {
                return Err(invalid!(attr, "unknown or duplicate prop"));
            }
            let path = bound_value(value, self)?;
            out.reserve(key.len() + path.len())?;
            props.insert(key.to_owned(), path);
        }
        if props.len() != component.fields.len() {
            return Err(invalid!(node, "missing required prop"));
        }
        component.used.set(true);
        self.expansions.set(self.expansions.get() + 1);
        let child = Scope {
            modules: self.modules,
            imports: self.imports,
            module,
            props: Some(props),
            depth: self.depth + 1,
            expansions: self.expansions,
        };
        let placement = if matches!(placement, Placement::Row) {
            Placement::Plain
        } else {
            placement
        };
        element(component.root, placement, &child, out)
    }
}

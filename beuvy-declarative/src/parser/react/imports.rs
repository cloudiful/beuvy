use super::*;
use bevy::asset::{AssetPath, LoadContext};
use std::collections::BTreeMap;

pub(super) type Bindings = BTreeMap<String, usize>;

pub(super) fn parse<'a>(allocator: &'a Allocator, source: &'a str) -> Result<Program<'a>, Error> {
    let parsed = Parser::new(allocator, source, SourceType::tsx())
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
        return Err(invalid!(program, "directives are not supported"));
    }
    Ok(program)
}

fn safe_path(path: &str) -> bool {
    path.len() <= 256
        && path
            .strip_prefix("./")
            .and_then(|p| p.strip_suffix(".tsx"))
            .is_some_and(|stem| {
                stem.split('/').all(|part| {
                    !part.is_empty()
                        && part
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
                })
            })
}

fn discover(
    source: &str,
    path: &AssetPath<'_>,
    paths: &mut Vec<AssetPath<'static>>,
) -> Result<Bindings, Error> {
    let allocator = Allocator::default();
    let program = parse(&allocator, source)?;
    let mut bindings = Bindings::new();
    for statement in &program.body {
        let Statement::ImportDeclaration(import) = statement else {
            continue;
        };
        let relative = import.source.value.as_str().unwrap_or_default();
        let Some(specs) = &import.specifiers else {
            return Err(invalid!(import, "expected a named component import"));
        };
        if specs.is_empty()
            || import.phase.is_some()
            || import.with_clause.is_some()
            || import.import_kind != ImportOrExportKind::Value
            || !safe_path(relative)
            || import.source.span.size() as usize != relative.len() + 2
        {
            return Err(invalid!(
                import,
                "expected a named import from a canonical ./path.tsx"
            ));
        }
        let target = path
            .resolve_embed_str(relative)
            .map_err(|e| Error::InvalidDsl(e.to_string()))?;
        let module = match paths.iter().position(|p| p == &target) {
            Some(id) => id,
            None if paths.len() < 64 => {
                paths.push(target);
                paths.len() - 1
            }
            None => return Err(invalid!(import, "too many TSX modules")),
        };
        if bindings.len() + specs.len() > 4096 {
            return Err(invalid!(import, "too many TSX imports"));
        }
        for spec in specs {
            let ImportDeclarationSpecifier::ImportSpecifier(item) = spec else {
                return Err(invalid!(spec, "expected a named component import"));
            };
            let name = item.local.name.as_str();
            if item.import_kind != ImportOrExportKind::Value
                || !matches!(&item.imported, ModuleExportName::IdentifierName(id) if id.name == name)
                || bindings.insert(name.to_owned(), module).is_some()
            {
                return Err(invalid!(
                    item,
                    "expected a unique named component import without aliases"
                ));
            }
        }
    }
    Ok(bindings)
}

fn depth(id: usize, imports: &[Bindings], depths: &mut [Option<usize>]) -> Result<usize, Error> {
    if let Some(value) = depths[id] {
        return if value == 0 {
            Err(Error::InvalidDsl("cyclic TSX imports".into()))
        } else {
            Ok(value)
        };
    }
    depths[id] = Some(0);
    let mut value = 1;
    for &next in imports[id].values() {
        value = value.max(1 + depth(next, imports, depths)?);
        if value > 16 {
            return Err(Error::InvalidDsl("TSX imports exceed depth limit".into()));
        }
    }
    depths[id] = Some(value);
    Ok(value)
}

pub(crate) async fn load_tsx(
    raw: &str,
    context: &mut LoadContext<'_>,
    registry: &crate::NativeRegistry,
) -> Result<DeclarativeUiAsset, Error> {
    if raw.len() > MAX_TSX_BYTES {
        return Err(Error::InvalidDsl("oversized TSX page".into()));
    }
    let mut paths = vec![context.path().clone()];
    let mut imports = vec![discover(raw, context.path(), &mut paths)?];
    let mut sources = Vec::new();
    let mut size = raw.len();
    while imports.len() < paths.len() {
        let path = paths[imports.len()].clone();
        let bytes = context
            .read_asset_bytes(path.clone())
            .await
            .map_err(|e| Error::InvalidDsl(format!("{path}: {e}")))?;
        if bytes.len() > MAX_TSX_BYTES - size {
            return Err(Error::InvalidDsl("oversized TSX module graph".into()));
        }
        size += bytes.len();
        let source = String::from_utf8(bytes).map_err(|e| Error::InvalidUtf8(e.to_string()))?;
        imports.push(
            discover(&source, &path, &mut paths)
                .map_err(|e| Error::InvalidDsl(format!("{path}: {e}")))?,
        );
        sources.push(source);
    }
    depth(0, &imports, &mut vec![None; imports.len()])?;
    let allocator = Allocator::default();
    let programs = std::iter::once(raw)
        .chain(sources.iter().map(String::as_str))
        .map(|source| parse(&allocator, source))
        .collect::<Result<Vec<_>, _>>()?;
    finish(component::lower_modules(&programs, &imports)?, registry)
}

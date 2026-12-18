use std::collections::BTreeSet;

use beuvy_schema::{NativeComponentSpec, NativePropKind};

use crate::{CodegenError, GeneratedFiles, GeneratorConfig, UiSchema, UiWorkspaceMode, generate};

pub fn generate_with_native_components(
    schema: &UiSchema,
    config: &GeneratorConfig,
    components: &[NativeComponentSpec],
) -> Result<GeneratedFiles, CodegenError> {
    let mut generated = generate(schema, config)?;
    let path = config.ui_root.join("src/native-components.d.ts");
    if components.is_empty() {
        generated.stale_files.push(path);
    } else {
        generated.files.insert(
            path,
            native_component_declarations(components, config.mode)?,
        );
    }
    Ok(generated)
}

pub fn native_component_declarations(
    components: &[NativeComponentSpec],
    mode: UiWorkspaceMode,
) -> Result<String, CodegenError> {
    let tsx = mode == UiWorkspaceMode::Tsx;
    let mut output = String::from(crate::typescript::HEADER);
    if !tsx {
        output
            .push_str("import 'vue';\n\ndeclare module 'vue' {\n  interface GlobalComponents {\n");
    }
    let mut names = BTreeSet::new();
    let mut named_slots = BTreeSet::new();
    for spec in components {
        spec.validate()
            .map_err(|message| CodegenError::InvalidSchema { message })?;
        let name = spec.name;
        if !names.insert(name) {
            return Err(CodegenError::InvalidSchema {
                message: format!("duplicate native component `{name}`"),
            });
        }
        let indent = if tsx {
            named_slots.extend(spec.slots.iter().copied().filter(|slot| *slot != "default"));
            let children = if spec.slots.is_empty() {
                "never"
            } else if spec.slots.contains(&"default") {
                "JSX.Child | JSX.Child[]"
            } else {
                "JSX.Element | JSX.Element[]"
            };
            output.push_str(&format!("declare const {name}: (props: {{\n  className?: string;\n  children?: {children};\n  key?: string | number;\n"));
            "  "
        } else {
            output.push_str(&format!(
                "    {name}: new () => {{\n      $props: {{\n        class?: string;\n"
            ));
            "        "
        };
        for prop in spec.props {
            let optional = if prop.required { "" } else { "?" };
            let ty = match prop.kind {
                NativePropKind::Number => "number".to_owned(),
                NativePropKind::Boolean => "boolean".to_owned(),
                NativePropKind::String => "string".to_owned(),
                NativePropKind::Enum(values) => string_union(values.iter().copied()),
            };
            output.push_str(&format!("{indent}{}{optional}: {ty};\n", prop.name));
        }
        for event in spec.events {
            let mut suffix = event.to_string();
            suffix[..1].make_ascii_uppercase();
            let result = if tsx { "JSX.Action" } else { "void" };
            output.push_str(&format!("{indent}on{suffix}?: () => {result};\n"));
        }
        if tsx {
            output.push_str("}) => JSX.Element;\n");
        } else {
            output.push_str("      };\n      $slots: {\n");
            let node = if mode == UiWorkspaceMode::Lite {
                "unknown"
            } else {
                "import('vue').VNode"
            };
            for slot in spec.slots {
                output.push_str(&format!("        {slot}?: () => {node}[];\n"));
            }
            output.push_str("      };\n    };\n");
        }
    }
    if !tsx {
        output.push_str("  }\n}\n");
    } else if !named_slots.is_empty() {
        let names = string_union(named_slots);
        output.push_str(&format!("declare namespace JSX {{\n  interface IntrinsicElements {{\n    slot: {{ name: {names}; children?: Child | Child[] }};\n  }}\n}}\n"));
    }
    Ok(output)
}

fn string_union<'a>(values: impl IntoIterator<Item = &'a str>) -> String {
    values
        .into_iter()
        .map(crate::workspace::json_string)
        .collect::<Vec<_>>()
        .join(" | ")
}

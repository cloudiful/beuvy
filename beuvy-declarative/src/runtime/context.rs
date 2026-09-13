use crate::value::UiValue;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct DeclarativeUiBuildContext {
    root: UiValue,
    scope: UiValue,
    local_state: HashMap<String, UiValue>,
}

impl Default for DeclarativeUiBuildContext {
    fn default() -> Self {
        Self {
            root: UiValue::Null,
            scope: UiValue::Null,
            local_state: HashMap::new(),
        }
    }
}

impl DeclarativeUiBuildContext {
    pub fn with_root(mut self, value: UiValue) -> Self {
        self.root = value.clone();
        self.scope = value;
        self
    }

    pub fn root(&self) -> &UiValue {
        &self.root
    }

    pub fn with_local_state(mut self, values: impl IntoIterator<Item = (String, UiValue)>) -> Self {
        self.local_state = values.into_iter().collect();
        self
    }

    pub fn with_merged_local_state(
        mut self,
        defaults: impl IntoIterator<Item = (String, UiValue)>,
    ) -> Self {
        let mut merged = defaults.into_iter().collect::<HashMap<_, _>>();
        merged.extend(self.local_state);
        self.local_state = merged;
        self
    }

    pub(crate) fn local_state(&self) -> &HashMap<String, UiValue> {
        &self.local_state
    }

    pub fn local_state_values(&self) -> &HashMap<String, UiValue> {
        &self.local_state
    }

    pub(crate) fn with_template_iteration(
        &self,
        item: UiValue,
        item_alias: &str,
        index_alias: Option<&str>,
        index: usize,
    ) -> Self {
        let mut context = self.clone();
        context.local_state.insert(item_alias.to_string(), item);
        if let Some(index_alias) = index_alias {
            context
                .local_state
                .insert(index_alias.to_string(), UiValue::from(index));
        }
        context
    }

    pub(crate) fn resolve<'a>(&'a self, path: &str) -> Option<&'a UiValue> {
        if path.is_empty() {
            return None;
        }
        if path == "props" {
            return Some(&self.root);
        }
        let path = path.strip_prefix("props.").unwrap_or(path);
        if path.is_empty() {
            return None;
        }
        if let Some(value) = self.local_state.get(path) {
            return Some(value);
        }
        if let Some((head, tail)) = path.split_once('.')
            && let Some(value) = self.local_state.get(head)
        {
            return resolve_path(value, tail);
        }
        resolve_path(&self.scope, path).or_else(|| resolve_path(&self.root, path))
    }

    pub(crate) fn template_items(&self, source: &str) -> &[UiValue] {
        self.resolve(source)
            .and_then(UiValue::list_items)
            .unwrap_or_default()
    }

    pub fn text(&self, path: &str) -> Option<&str> {
        self.resolve(path)?.text()
    }

    pub fn bool(&self, path: &str) -> Option<bool> {
        self.resolve(path)?.bool()
    }

    pub fn string(&self, path: &str) -> Option<String> {
        if let Some(base) = path.strip_suffix(".length")
            && let Some(list) = self.resolve(base)
            && let Some(items) = list.list_items()
        {
            return Some(items.len().to_string());
        }
        let value = self.resolve(path)?;
        if let Some(text) = value.text() {
            return Some(text.to_string());
        }
        if let Some(number) = value.number() {
            return Some(number.to_string());
        }
        value.bool().map(|value| value.to_string())
    }

    pub fn number(&self, path: &str) -> Option<f64> {
        self.resolve(path)?.number()
    }
}

pub fn resolve_path<'a>(value: &'a UiValue, path: &str) -> Option<&'a UiValue> {
    let mut current = value;
    for segment in path.split('.') {
        if segment.is_empty() {
            return None;
        }
        current = current.field(segment)?;
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_iteration_requires_item_alias_for_item_fields() {
        let item = UiValue::object([("label", UiValue::from("Slot 1"))]);
        let context = DeclarativeUiBuildContext::default()
            .with_root(UiValue::object([("root_label", UiValue::from("Root"))]))
            .with_template_iteration(item, "entry", None, 0);

        assert_eq!(context.text("entry.label"), Some("Slot 1"));
        assert_eq!(context.text("label"), None);
        assert_eq!(context.text("root_label"), Some("Root"));
    }

    #[test]
    fn props_resolves_to_root_value() {
        let root = UiValue::object([("title", UiValue::from("Hello"))]);
        let context = DeclarativeUiBuildContext::default().with_root(root.clone());
        assert_eq!(context.resolve("props"), Some(&root));
        assert_eq!(
            context.resolve("props.title").and_then(|v| v.text()),
            Some("Hello")
        );
    }

    #[test]
    fn props_prefix_is_equivalent_to_bare_path() {
        let root = UiValue::object([
            ("title", UiValue::from("T")),
            ("nested", UiValue::object([("value", UiValue::from("V"))])),
        ]);
        let context = DeclarativeUiBuildContext::default().with_root(root);

        assert_eq!(context.string("props.title"), context.string("title"));
        assert_eq!(
            context.string("props.nested.value"),
            context.string("nested.value")
        );
        assert_eq!(
            context.resolve("props.nested.value"),
            context.resolve("nested.value")
        );
    }

    #[test]
    fn local_state_priority_over_root_for_bare_and_props_paths() {
        let root = UiValue::object([("title", UiValue::from("root"))]);
        let context = DeclarativeUiBuildContext::default()
            .with_root(root)
            .with_local_state([("title".to_string(), UiValue::from("local"))]);

        // bare path prioritizes local_state
        assert_eq!(context.string("title"), Some("local".to_string()));
        // props. prefix also prioritizes local_state after stripping (same as bare)
        assert_eq!(context.string("props.title"), Some("local".to_string()));
        // nested local priority
        let root2 = UiValue::object([("info", UiValue::object([("name", UiValue::from("root"))]))]);
        let local_info = UiValue::object([("name", UiValue::from("local"))]);
        let context2 = DeclarativeUiBuildContext::default()
            .with_root(root2)
            .with_local_state([("info".to_string(), local_info)]);
        assert_eq!(context2.string("info.name"), Some("local".to_string()));
        assert_eq!(
            context2.string("props.info.name"),
            Some("local".to_string())
        );
    }

    #[test]
    fn template_items_resolves_props_items() {
        let items = UiValue::list([
            UiValue::object([("name", UiValue::from("a"))]),
            UiValue::object([("name", UiValue::from("b"))]),
            UiValue::object([("name", UiValue::from("c"))]),
        ]);
        let root = UiValue::object([("items", items.clone())]);
        let context = DeclarativeUiBuildContext::default().with_root(root);

        // bare path
        assert_eq!(context.template_items("items").len(), 3);
        // props. prefix
        assert_eq!(context.template_items("props.items").len(), 3);
        // props exact is object, not list
        assert_eq!(context.template_items("props").len(), 0);
    }

    #[test]
    fn string_props_items_length_returns_list_len() {
        let items = UiValue::list([
            UiValue::object([("name", UiValue::from("Engine"))]),
            UiValue::object([("name", UiValue::from("Shield"))]),
            UiValue::object([("name", UiValue::from("Fuel"))]),
        ]);
        let root = UiValue::object([("title", UiValue::from("Beuvy")), ("items", items)]);
        let context = DeclarativeUiBuildContext::default().with_root(root);

        assert_eq!(context.string("props.title"), Some("Beuvy".to_string()));
        assert_eq!(context.string("props.items.length"), Some("3".to_string()));
        assert_eq!(context.string("items.length"), Some("3".to_string()));

        let empty_root = UiValue::object([("items", UiValue::list([]))]);
        let empty_ctx = DeclarativeUiBuildContext::default().with_root(empty_root);
        assert_eq!(
            empty_ctx.string("props.items.length"),
            Some("0".to_string())
        );
    }

    #[test]
    fn props_with_local_items_prioritizes_local_for_template_and_length() {
        let root_items = UiValue::list([UiValue::object([("name", UiValue::from("root"))])]);
        let local_items = UiValue::list([
            UiValue::object([("name", UiValue::from("local1"))]),
            UiValue::object([("name", UiValue::from("local2"))]),
        ]);
        let context = DeclarativeUiBuildContext::default()
            .with_root(UiValue::object([("items", root_items)]))
            .with_local_state([("items".to_string(), local_items.clone())]);

        // local overrides root for both bare and props forms
        assert_eq!(context.template_items("items").len(), 2);
        assert_eq!(context.template_items("props.items").len(), 2);
        assert_eq!(context.string("items.length"), Some("2".to_string()));
        assert_eq!(context.string("props.items.length"), Some("2".to_string()));
    }
}

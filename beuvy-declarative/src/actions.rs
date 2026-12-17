use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct DeclarativeActionSpec {
    pub action_id: &'static str,
    pub param_names: Vec<&'static str>,
}

pub type ResolveDeclarativeAction = fn(&str) -> Option<DeclarativeActionSpec>;

static ACTION_RESOLVER: OnceLock<ResolveDeclarativeAction> = OnceLock::new();

pub fn set_action_resolver(resolver: ResolveDeclarativeAction) {
    let _ = ACTION_RESOLVER.set(resolver);
}

pub fn resolve_action_spec(name: &str) -> Option<DeclarativeActionSpec> {
    ACTION_RESOLVER.get().and_then(|resolver| resolver(name))
}

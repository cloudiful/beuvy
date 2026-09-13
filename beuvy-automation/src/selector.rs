use crate::registry::UiRefEntry;

/// Stable, non-`Entity` address for an automation target.
///
/// Every populated field must match the registry entry; an empty selector never
/// matches. Prefer `ref_id` for declarative nodes and `test_id` for untagged
/// native UI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "automation", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSelector {
    pub test_id: Option<String>,
    pub ref_id: Option<String>,
    pub role: Option<String>,
    pub name: Option<String>,
}

impl UiSelector {
    pub fn ref_id(ref_id: impl Into<String>) -> Self {
        Self {
            ref_id: Some(ref_id.into()),
            ..Self::default()
        }
    }

    pub fn test_id(test_id: impl Into<String>) -> Self {
        Self {
            test_id: Some(test_id.into()),
            ..Self::default()
        }
    }

    pub fn role(role: impl Into<String>) -> Self {
        Self {
            role: Some(role.into()),
            ..Self::default()
        }
    }

    pub fn name(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.test_id.is_none()
            && self.ref_id.is_none()
            && self.role.is_none()
            && self.name.is_none()
    }

    pub fn matches(&self, entry: &UiRefEntry) -> bool {
        if self.is_empty() {
            return false;
        }
        field_matches(self.test_id.as_deref(), entry.test_id.as_deref())
            && field_matches(self.ref_id.as_deref(), entry.ref_id.as_deref())
            && field_matches(self.role.as_deref(), entry.role.as_deref())
            && field_matches(self.name.as_deref(), entry.name.as_deref())
    }
}

fn field_matches(wanted: Option<&str>, actual: Option<&str>) -> bool {
    wanted.is_none_or(|wanted| actual == Some(wanted))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ref_id: Option<&str>, test_id: Option<&str>, role: Option<&str>) -> UiRefEntry {
        UiRefEntry {
            entity: bevy::ecs::entity::Entity::PLACEHOLDER,
            ref_id: ref_id.map(str::to_string),
            test_id: test_id.map(str::to_string),
            node_id: None,
            role: role.map(str::to_string),
            name: None,
        }
    }

    #[test]
    fn empty_selector_never_matches() {
        assert!(!UiSelector::default().matches(&entry(Some("a"), None, None)));
    }

    #[test]
    fn populated_fields_must_all_match() {
        let candidate = entry(Some("save"), Some("btn-save"), Some("button"));
        assert!(UiSelector::ref_id("save").matches(&candidate));
        assert!(
            UiSelector {
                ref_id: Some("save".to_string()),
                role: Some("button".to_string()),
                ..UiSelector::default()
            }
            .matches(&candidate)
        );
        assert!(
            !UiSelector {
                ref_id: Some("save".to_string()),
                role: Some("link".to_string()),
                ..UiSelector::default()
            }
            .matches(&candidate)
        );
        assert!(!UiSelector::ref_id("cancel").matches(&candidate));
    }
}

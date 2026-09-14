//! Declarative multi-step scenario model built on the semantic selector path.
//!
//! A scenario is a named list of [`TestStep`]s. `Action` steps queue a Phase 1
//! [`UiAction`] against a [`UiSelector`] and assert the resulting
//! [`UiSnapshot`] state; `Capture` steps are visual-evidence checkpoints the
//! native runner fills in with screenshots. Nothing here uses screen
//! coordinates or raw `Entity` handles. Built-in scenarios live in
//! [`super::builtin`].

use crate::action::UiAction;
use crate::selector::UiSelector;
use crate::snapshot::UiSnapshot;

/// Expected snapshot fields after an action. Unset fields are not checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TestExpectation {
    pub role: Option<String>,
    pub visible: Option<bool>,
    pub enabled: Option<bool>,
    pub focused: Option<bool>,
    pub open: Option<bool>,
    pub value: Option<String>,
}

impl TestExpectation {
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }

    /// Verifies every populated expectation against `snapshot`.
    pub fn check(&self, snapshot: &UiSnapshot) -> Result<(), String> {
        check_field("role", &self.role, snapshot.role.as_ref())?;
        check_field("visible", &self.visible, Some(&snapshot.visible))?;
        check_field("enabled", &self.enabled, Some(&snapshot.enabled))?;
        check_field("focused", &self.focused, Some(&snapshot.focused))?;
        check_field("open", &self.open, snapshot.open.as_ref())?;
        check_field("value", &self.value, snapshot.value.as_ref())?;
        Ok(())
    }
}

fn check_field<T: std::fmt::Debug + PartialEq>(
    label: &str,
    expected: &Option<T>,
    actual: Option<&T>,
) -> Result<(), String> {
    let Some(expected) = expected else {
        return Ok(());
    };
    if actual == Some(expected) {
        return Ok(());
    }
    Err(format!("expected {label}={expected:?}, got {actual:?}"))
}

/// One step in a [`TestScenario`].
#[derive(Debug, Clone, PartialEq)]
pub enum TestStep {
    /// Apply `action` to `target`, then check `expect` against the snapshot.
    Action {
        label: String,
        target: UiSelector,
        action: UiAction,
        expect: TestExpectation,
    },
    /// Visual-evidence checkpoint; the native runner attaches a screenshot.
    Capture { label: String },
}

/// A named sequence of steps executed by [`UiTestDriver`](crate::testing::UiTestDriver).
#[derive(Debug, Clone, PartialEq)]
pub struct TestScenario {
    pub name: String,
    pub steps: Vec<TestStep>,
}

impl TestScenario {
    pub fn new(name: impl Into<String>, steps: Vec<TestStep>) -> Self {
        Self {
            name: name.into(),
            steps,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> UiSnapshot {
        UiSnapshot {
            target: UiSelector::default(),
            role: Some("select".to_string()),
            visible: true,
            enabled: true,
            focused: false,
            open: Some(true),
            value: Some("en".to_string()),
            bounds: None,
            rotation: None,
            z_index: None,
            frames_elapsed: 0,
            emitted_actions: Vec::new(),
        }
    }

    #[test]
    fn expectation_checks_only_populated_fields() {
        let open = TestExpectation::default().open(true).visible(true);
        assert!(open.check(&snapshot()).is_ok());
        assert!(
            TestExpectation::default()
                .open(false)
                .check(&snapshot())
                .is_err()
        );
        assert!(
            TestExpectation::default()
                .value("zh")
                .check(&snapshot())
                .is_err()
        );
        assert!(TestExpectation::default().check(&snapshot()).is_ok());
    }
}

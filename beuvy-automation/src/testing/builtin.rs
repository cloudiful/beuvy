//! Built-in multi-step scenarios for the semantic testkit.

use super::scenario::{TestExpectation, TestScenario, TestStep};
use crate::action::UiAction;
use crate::selector::UiSelector;

/// Canonical name of the built-in open/select flow.
pub const SCENARIO_SELECT_FLOW: &str = "select-flow";
/// Select name used by the built-in select flow fixture.
pub const SELECT_FLOW_NAME: &str = "language";
/// Option selected by the built-in select flow.
pub const SELECT_FLOW_VALUE: &str = "zh";

/// Built-in open -> capture -> select -> capture scenario for a named select.
pub fn select_flow() -> TestScenario {
    let selector = UiSelector {
        role: Some("select".to_string()),
        name: Some(SELECT_FLOW_NAME.to_string()),
        ..UiSelector::default()
    };
    TestScenario::new(
        SCENARIO_SELECT_FLOW,
        vec![
            TestStep::Action {
                label: "open-language".to_string(),
                target: selector.clone(),
                action: UiAction::Open,
                expect: TestExpectation::default()
                    .open(true)
                    .visible(true)
                    .enabled(true)
                    .focused(false),
            },
            TestStep::Capture {
                label: "language-open".to_string(),
            },
            TestStep::Action {
                label: "select-zh".to_string(),
                target: selector,
                action: UiAction::Select {
                    value: SELECT_FLOW_VALUE.to_string(),
                },
                expect: TestExpectation::default()
                    .open(false)
                    .value(SELECT_FLOW_VALUE)
                    .visible(true)
                    .enabled(true),
            },
            TestStep::Capture {
                label: "language-selected".to_string(),
            },
        ],
    )
}

/// Names of all built-in scenarios.
pub fn builtin_names() -> &'static [&'static str] {
    &[SCENARIO_SELECT_FLOW]
}

/// Looks up a built-in scenario by name.
pub fn builtin(name: &str) -> Option<TestScenario> {
    match name {
        SCENARIO_SELECT_FLOW => Some(select_flow()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_flow_shape_is_stable() {
        let scenario = select_flow();
        assert_eq!(scenario.name, SCENARIO_SELECT_FLOW);
        assert_eq!(scenario.steps.len(), 4);
        assert_eq!(builtin(SCENARIO_SELECT_FLOW), Some(scenario));
        assert!(builtin_names().contains(&SCENARIO_SELECT_FLOW));
        assert!(builtin("bogus").is_none());
    }
}

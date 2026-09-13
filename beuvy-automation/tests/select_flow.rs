//! Headless semantic coverage for the extracted testkit `select-flow`.
//!
//! Drives the real Phase 1 message/registry path and asserts state through
//! [`UiSnapshot`], never through coordinates or raw entities.

mod common;

use beuvy_automation::testing::{
    DEFAULT_MAX_WAIT_FRAMES, SCENARIO_SELECT_FLOW, SELECT_FLOW_VALUE, StepKind, TestExpectation,
    TestScenario, TestStep, UiTestDriver,
};
use beuvy_automation::{UiAction, UiHandle, UiSelector};
use common::{spawn_select, test_app};

fn select_fixture() -> bevy::prelude::App {
    let mut app = test_app();
    spawn_select(
        &mut app,
        "language",
        "language",
        "en",
        &[("en", false), ("zh", false)],
    );
    app.update();
    app
}

#[test]
fn select_flow_opens_and_selects_with_snapshot_assertions() {
    let mut app = select_fixture();
    let mut driver = UiTestDriver::from_builtin(SCENARIO_SELECT_FLOW).expect("builtin scenario");
    driver.run(&mut app, 32).expect("scenario should pass");

    let report = driver.report();
    assert_eq!(report.status, "pass");
    assert_eq!(report.scenario, SCENARIO_SELECT_FLOW);
    assert_eq!(report.steps.len(), 4);
    assert_eq!(report.steps[0].kind, StepKind::Action);
    assert_eq!(report.steps[1].kind, StepKind::Capture);
    assert_eq!(report.steps[2].kind, StepKind::Action);

    let opened = report.steps[0].target.as_ref().expect("open target");
    assert_eq!(opened.role.as_deref(), Some("select"));
    assert_eq!(opened.open, Some(true));
    assert_eq!(opened.value.as_deref(), Some("en"));
    assert!(opened.visible && opened.enabled && !opened.focused);
    assert_eq!(report.steps[0].action.as_deref(), Some("open"));
    assert_eq!(report.steps[0].effect.as_deref(), Some("opened"));

    let selected = report.steps[2].target.as_ref().expect("select target");
    assert_eq!(selected.open, Some(false));
    assert_eq!(selected.value.as_deref(), Some(SELECT_FLOW_VALUE));
    assert_eq!(report.steps[2].action.as_deref(), Some("select(zh)"));
    assert_eq!(report.steps[2].effect.as_deref(), Some("selected(zh)"));

    let json = report.to_json();
    assert!(json.contains("\"status\": \"pass\""));
    assert!(json.contains("\"name\": \"language\""));
    assert!(json.contains("\"value\": \"zh\""));
    assert!(json.contains("\"kind\": \"capture\""));
}

#[test]
fn snapshot_after_run_reflects_selected_value() {
    let mut app = select_fixture();
    let mut driver = UiTestDriver::from_builtin(SCENARIO_SELECT_FLOW).expect("builtin scenario");
    driver.run(&mut app, 32).expect("scenario should pass");

    let snapshot = UiHandle::from_ref_id("language")
        .snapshot(app.world_mut())
        .expect("snapshot after run");
    assert_eq!(snapshot.value.as_deref(), Some("zh"));
    assert_eq!(snapshot.open, Some(false));
    assert!(snapshot.visible && snapshot.enabled);
    assert_eq!(snapshot.role.as_deref(), Some("select"));
}

#[test]
fn mismatch_fails_with_step_label() {
    let mut app = select_fixture();
    let scenario = TestScenario::new(
        "bad-expectation",
        vec![TestStep::Action {
            label: "expect-fr".to_string(),
            target: UiSelector {
                role: Some("select".to_string()),
                name: Some("language".to_string()),
                ..UiSelector::default()
            },
            action: UiAction::Open,
            expect: TestExpectation::default().value("fr"),
        }],
    );
    let mut driver = UiTestDriver::new(scenario);
    let error = driver.run(&mut app, 8).expect_err("must fail");
    assert!(error.contains("expect-fr"), "error names the step: {error}");
    assert_eq!(driver.report().status, "fail");
}

#[test]
fn unresolved_target_times_out_bounded() {
    let mut app = test_app();
    let scenario = TestScenario::new(
        "missing-target",
        vec![TestStep::Action {
            label: "missing".to_string(),
            target: UiSelector {
                role: Some("select".to_string()),
                name: Some("absent".to_string()),
                ..UiSelector::default()
            },
            action: UiAction::Open,
            expect: TestExpectation::default(),
        }],
    );
    let mut driver = UiTestDriver::new(scenario);
    let error = driver
        .run(&mut app, DEFAULT_MAX_WAIT_FRAMES + 8)
        .expect_err("must fail");
    assert!(error.contains("missing"), "error names the step: {error}");
    assert_eq!(driver.report().status, "fail");
}

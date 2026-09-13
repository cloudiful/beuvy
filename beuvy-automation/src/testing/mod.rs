//! Reusable semantic UI testkit built on the Phase 1 selector/action path.
//!
//! The testkit drives real apps headlessly (or frame-by-frame from a native
//! runner) through [`UiSelector`](crate::UiSelector) /
//! [`UiAction`](crate::UiAction) / [`UiSnapshot`](crate::UiSnapshot): no screen
//! coordinates, no raw `Entity` handles. [`TestScenario`]s describe multi-step
//! flows, [`UiTestDriver`] executes them, and [`UiTestReport`] renders the
//! structured artifact bound to screenshots taken at `Capture` steps.

mod builtin;
mod driver;
mod json;
mod report;
mod scenario;

pub use builtin::{
    SCENARIO_SELECT_FLOW, SELECT_FLOW_NAME, SELECT_FLOW_VALUE, builtin, builtin_names, select_flow,
};
pub use driver::{DEFAULT_MAX_WAIT_FRAMES, UiTestDriver};
pub use report::{StepKind, UiStepRecord, UiTargetRecord, UiTestReport};
pub use scenario::{TestExpectation, TestScenario, TestStep};

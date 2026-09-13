//! Generic frame-stepped driver for semantic UI scenarios.
//!
//! [`UiTestDriver`] walks a [`TestScenario`], resolving each `Action` target
//! through [`UiRefRegistry`] and applying it with the same
//! `UiAction` -> existing-component pipeline as [`UiHandle`](crate::UiHandle),
//! then asserts the read-only [`UiSnapshot`](crate::UiSnapshot). `Capture`
//! steps expose a pending checkpoint the native screenshot layer resolves
//! through [`UiTestDriver::resolve_capture`]; headless runs auto-resolve them.

use crate::action::UiEffect;
use crate::apply::apply_ui_action;
use crate::registry::UiRefRegistry;
use crate::snapshot::build_snapshot;
use crate::testing::report::{self, StepKind, UiStepRecord, UiTestReport};
use crate::testing::scenario::{TestScenario, TestStep};
use bevy::diagnostic::FrameCount;
use bevy::prelude::*;

/// Frames an action target may stay unresolved before the driver errors.
pub const DEFAULT_MAX_WAIT_FRAMES: u64 = 600;

/// Frame-stepped executor for a [`TestScenario`].
#[derive(Debug, Resource)]
pub struct UiTestDriver {
    scenario: TestScenario,
    cursor: usize,
    frames: u64,
    wait_frames: u64,
    auto_capture: bool,
    capture_pending: Option<String>,
    done: bool,
    error: Option<String>,
    steps: Vec<UiStepRecord>,
}

impl UiTestDriver {
    pub fn new(scenario: TestScenario) -> Self {
        Self {
            scenario,
            cursor: 0,
            frames: 0,
            wait_frames: 0,
            auto_capture: false,
            capture_pending: None,
            done: false,
            error: None,
            steps: Vec::new(),
        }
    }

    /// Builds a driver for a built-in scenario name.
    pub fn from_builtin(name: &str) -> Option<Self> {
        crate::testing::builtin::builtin(name).map(Self::new)
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Label of the capture step waiting for a screenshot, if any.
    pub fn capture_pending(&self) -> Option<&str> {
        self.capture_pending.as_deref()
    }

    /// Advances one frame. Applies at most one action step, or parks on the
    /// next capture step until the native layer resolves it.
    pub fn tick(&mut self, world: &mut World) {
        if self.done || self.error.is_some() {
            return;
        }
        self.frames = world
            .get_resource::<FrameCount>()
            .map_or(self.frames + 1, |count| u64::from(count.0));
        if self.capture_pending.is_some() || self.cursor >= self.scenario.steps.len() {
            self.done = self.cursor >= self.scenario.steps.len();
            return;
        }
        let step = self.scenario.steps[self.cursor].clone();
        match step {
            TestStep::Capture { label } => {
                if self.auto_capture {
                    self.record_capture(label, None, None, self.frames);
                } else {
                    self.capture_pending = Some(label);
                }
            }
            TestStep::Action {
                label,
                target,
                action,
                expect,
            } => self.run_action(world, label, target, action, expect),
        }
    }

    /// Resolves the pending capture step with its screenshot evidence.
    pub fn resolve_capture(&mut self, screenshot: &str, image_size: [u32; 2], frame: u64) {
        if let Some(label) = self.capture_pending.take() {
            self.record_capture(label, Some(screenshot.to_string()), Some(image_size), frame);
        }
    }

    /// Fails the run when a capture cannot produce usable visual evidence.
    pub fn fail_capture(&mut self, message: impl Into<String>) {
        self.capture_pending = None;
        self.error = Some(message.into());
    }

    /// Headless convenience: updates `app` until the scenario finishes.
    ///
    /// Capture steps are recorded without screenshots.
    pub fn run(&mut self, app: &mut App, max_frames: u64) -> Result<(), String> {
        self.auto_capture = true;
        for _ in 0..max_frames {
            if self.done || self.error.is_some() {
                break;
            }
            app.update();
            self.tick(app.world_mut());
        }
        if let Some(error) = self.error.clone() {
            return Err(error);
        }
        if !self.done {
            return Err(format!(
                "scenario '{}' did not finish within {max_frames} frames",
                self.scenario.name
            ));
        }
        Ok(())
    }

    /// Structured artifact for the run so far, including failures.
    pub fn report(&self) -> UiTestReport {
        let (status, message) = if let Some(error) = &self.error {
            ("fail", error.clone())
        } else if self.done {
            ("pass", format!("{} steps", self.steps.len()))
        } else {
            ("running", format!("{} steps", self.steps.len()))
        };
        UiTestReport {
            scenario: self.scenario.name.clone(),
            status: status.to_string(),
            message,
            steps: self.steps.clone(),
        }
    }

    fn run_action(
        &mut self,
        world: &mut World,
        label: String,
        target: crate::selector::UiSelector,
        action: crate::action::UiAction,
        expect: crate::testing::scenario::TestExpectation,
    ) {
        let identity = {
            let Some(entry) = world
                .get_resource::<UiRefRegistry>()
                .and_then(|registry| registry.find(&target))
            else {
                self.wait_frames += 1;
                if self.wait_frames >= DEFAULT_MAX_WAIT_FRAMES {
                    self.error = Some(format!(
                        "{label}: target unresolved after {} frames",
                        self.wait_frames
                    ));
                }
                return;
            };
            (entry.name.clone(), entry.node_id.clone())
        };
        let effect = apply_ui_action(world, &target, action.clone());
        let Some(snapshot) = build_snapshot(world, &target) else {
            self.error = Some(format!("{label}: target vanished after apply"));
            return;
        };
        if effect == UiEffect::Unresolved {
            self.error = Some(format!("{label}: action unresolved"));
            return;
        }
        if let Err(message) = expect.check(&snapshot) {
            self.error = Some(format!("{label}: {message}"));
            return;
        }
        self.steps.push(UiStepRecord {
            label,
            kind: StepKind::Action,
            frame: self.frames,
            action: Some(report::action_label(&action)),
            effect: Some(report::effect_label(&effect)),
            target: Some(report::target_record(&snapshot, identity.0, identity.1)),
            screenshot: None,
            image_size: None,
        });
        self.wait_frames = 0;
        self.advance();
    }

    fn record_capture(
        &mut self,
        label: String,
        screenshot: Option<String>,
        image_size: Option<[u32; 2]>,
        frame: u64,
    ) {
        self.steps.push(UiStepRecord {
            label,
            kind: StepKind::Capture,
            frame,
            action: None,
            effect: None,
            target: None,
            screenshot,
            image_size,
        });
        self.advance();
    }

    fn advance(&mut self) {
        self.cursor += 1;
        if self.cursor >= self.scenario.steps.len() {
            self.done = true;
        }
    }
}

//! Structured artifacts for semantic test runs.
//!
//! A [`UiTestReport`] binds each scenario step to its resolved target mapping
//! (selector fields plus registry identity, never a raw `Entity`), the snapshot
//! state (`open`/`value`/`enabled`/`focused`/`visible`), layout bounds, the
//! action's [`UiEffect`], and, for capture steps, the screenshot file, image
//! size, and frame. JSON rendering lives in [`super::json`] so this model stays
//! dependency-free.

use crate::action::{UiAction, UiEffect};
use crate::selector::UiSelector;
use crate::snapshot::{UiBounds, UiSnapshot};

/// Which kind of step produced a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Action,
    Capture,
}

impl StepKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Action => "action",
            Self::Capture => "capture",
        }
    }
}

/// Snapshot state plus registry identity for one resolved target.
#[derive(Debug, Clone, PartialEq)]
pub struct UiTargetRecord {
    pub selector: UiSelector,
    pub role: Option<String>,
    pub name: Option<String>,
    pub node_id: Option<String>,
    pub visible: bool,
    pub enabled: bool,
    pub focused: bool,
    pub open: Option<bool>,
    pub value: Option<String>,
    pub bounds: Option<UiBounds>,
}

/// One executed scenario step.
#[derive(Debug, Clone, PartialEq)]
pub struct UiStepRecord {
    pub label: String,
    pub kind: StepKind,
    pub frame: u64,
    pub action: Option<String>,
    pub effect: Option<String>,
    pub target: Option<UiTargetRecord>,
    pub screenshot: Option<String>,
    pub image_size: Option<[u32; 2]>,
}

/// Full structured artifact for one scenario run.
#[derive(Debug, Clone, PartialEq)]
pub struct UiTestReport {
    pub scenario: String,
    pub status: String,
    pub message: String,
    pub steps: Vec<UiStepRecord>,
}

impl UiTestReport {
    /// Renders valid JSON without extra dependencies.
    pub fn to_json(&self) -> String {
        super::json::report_json(self)
    }
}

/// Builds the target record from a snapshot plus registry identity.
pub fn target_record(
    snapshot: &UiSnapshot,
    name: Option<String>,
    node_id: Option<String>,
) -> UiTargetRecord {
    UiTargetRecord {
        selector: snapshot.target.clone(),
        role: snapshot.role.clone(),
        name,
        node_id,
        visible: snapshot.visible,
        enabled: snapshot.enabled,
        focused: snapshot.focused,
        open: snapshot.open,
        value: snapshot.value.clone(),
        bounds: snapshot.bounds,
    }
}

/// Stable label for an action, e.g. `select(zh)`.
pub fn action_label(action: &UiAction) -> String {
    match action {
        UiAction::Activate => "activate".to_string(),
        UiAction::Open => "open".to_string(),
        UiAction::Close => "close".to_string(),
        UiAction::Select { value } => format!("select({value})"),
        UiAction::SetValue { value } => format!("set_value({value})"),
        UiAction::TypeText { text } => format!("type_text({text})"),
        UiAction::Press { key } => format!("press({key})"),
        UiAction::Scroll { dx, dy } => format!("scroll({dx},{dy})"),
        UiAction::Submit => "submit".to_string(),
        UiAction::WaitUntil { timeout_ms } => format!("wait_until({timeout_ms})"),
    }
}

/// Stable label for an applied action's effect.
pub fn effect_label(effect: &UiEffect) -> String {
    match effect {
        UiEffect::Activated => "activated".to_string(),
        UiEffect::LinkActivated => "link_activated".to_string(),
        UiEffect::Opened => "opened".to_string(),
        UiEffect::Closed => "closed".to_string(),
        UiEffect::Selected { value } => format!("selected({value})"),
        UiEffect::ValueSet { value } => format!("value_set({value})"),
        UiEffect::TextTyped { value } => format!("text_typed({value})"),
        UiEffect::Toggled { checked } => format!("toggled({checked})"),
        UiEffect::Submitted => "submitted".to_string(),
        UiEffect::Scrolled { dx, dy } => format!("scrolled({dx},{dy})"),
        UiEffect::Ready => "ready".to_string(),
        UiEffect::Disabled => "disabled".to_string(),
        UiEffect::Unsupported => "unsupported".to_string(),
        UiEffect::Unresolved => "unresolved".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_round_trip_action_and_effect() {
        assert_eq!(action_label(&UiAction::Open), "open");
        assert_eq!(
            action_label(&UiAction::Select {
                value: "zh".to_string()
            }),
            "select(zh)"
        );
        assert_eq!(effect_label(&UiEffect::Opened), "opened");
        assert_eq!(
            effect_label(&UiEffect::Selected {
                value: "zh".to_string()
            }),
            "selected(zh)"
        );
    }
}

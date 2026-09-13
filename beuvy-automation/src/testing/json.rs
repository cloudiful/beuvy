//! Hand-rolled JSON rendering for [`UiTestReport`] artifacts.
//!
//! Kept separate from the report data so the artifact model stays free of
//! serialization detail and the core crate needs no serde dependency.

use super::report::{UiStepRecord, UiTargetRecord, UiTestReport};
use crate::selector::UiSelector;
use crate::snapshot::UiBounds;

/// Renders the report as valid JSON.
pub fn report_json(report: &UiTestReport) -> String {
    let mut out = String::from("{\n");
    out.push_str(&format!("  \"scenario\": {},\n", quoted(&report.scenario)));
    out.push_str(&format!("  \"status\": {},\n", quoted(&report.status)));
    out.push_str(&format!("  \"message\": {},\n", quoted(&report.message)));
    out.push_str("  \"steps\": [\n");
    for (index, step) in report.steps.iter().enumerate() {
        let comma = if index + 1 == report.steps.len() {
            ""
        } else {
            ","
        };
        out.push_str(&format!("    {}{}\n", step_json(step), comma));
    }
    out.push_str("  ]\n}\n");
    out
}

fn step_json(step: &UiStepRecord) -> String {
    format!(
        "{{\"label\": {}, \"kind\": {}, \"frame\": {}, \"action\": {}, \"effect\": {}, \"target\": {}, \"screenshot\": {}, \"image_size\": {}}}",
        quoted(&step.label),
        quoted(step.kind.as_str()),
        step.frame,
        opt_string(step.action.as_deref()),
        opt_string(step.effect.as_deref()),
        step.target.as_ref().map_or("null".to_string(), target_json),
        opt_string(step.screenshot.as_deref()),
        step.image_size.map_or("null".to_string(), |size| format!(
            "{{\"width\": {}, \"height\": {}}}",
            size[0], size[1]
        )),
    )
}

fn target_json(target: &UiTargetRecord) -> String {
    format!(
        "{{\"selector\": {}, \"role\": {}, \"name\": {}, \"node_id\": {}, \"visible\": {}, \"enabled\": {}, \"focused\": {}, \"open\": {}, \"value\": {}, \"bounds\": {}}}",
        selector_json(&target.selector),
        opt_string(target.role.as_deref()),
        opt_string(target.name.as_deref()),
        opt_string(target.node_id.as_deref()),
        target.visible,
        target.enabled,
        target.focused,
        target.open.map_or("null".to_string(), |v| v.to_string()),
        opt_string(target.value.as_deref()),
        target.bounds.map_or("null".to_string(), bounds_json),
    )
}

fn selector_json(selector: &UiSelector) -> String {
    format!(
        "{{\"test_id\": {}, \"ref_id\": {}, \"role\": {}, \"name\": {}}}",
        opt_string(selector.test_id.as_deref()),
        opt_string(selector.ref_id.as_deref()),
        opt_string(selector.role.as_deref()),
        opt_string(selector.name.as_deref()),
    )
}

fn bounds_json(bounds: UiBounds) -> String {
    format!(
        "{{\"x\": {:.2}, \"y\": {:.2}, \"width\": {:.2}, \"height\": {:.2}}}",
        bounds.x, bounds.y, bounds.width, bounds.height
    )
}

fn opt_string(value: Option<&str>) -> String {
    value.map_or("null".to_string(), quoted)
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", escape_json(value))
}

fn escape_json(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace('\u{8}', "\\b")
        .replace('\u{c}', "\\f")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::report::{StepKind, UiStepRecord, UiTargetRecord, UiTestReport};

    fn report() -> UiTestReport {
        UiTestReport {
            scenario: "select-flow".to_string(),
            status: "pass".to_string(),
            message: "2 steps".to_string(),
            steps: vec![UiStepRecord {
                label: "open-language".to_string(),
                kind: StepKind::Action,
                frame: 3,
                action: Some("open".to_string()),
                effect: Some("opened".to_string()),
                target: Some(UiTargetRecord {
                    selector: UiSelector {
                        role: Some("select".to_string()),
                        name: Some("language".to_string()),
                        ..UiSelector::default()
                    },
                    role: Some("select".to_string()),
                    name: Some("language".to_string()),
                    node_id: None,
                    visible: true,
                    enabled: true,
                    focused: false,
                    open: Some(true),
                    value: Some("en".to_string()),
                    bounds: Some(UiBounds {
                        x: 1.0,
                        y: 2.0,
                        width: 3.0,
                        height: 4.0,
                    }),
                }),
                screenshot: None,
                image_size: None,
            }],
        }
    }

    #[test]
    fn json_binds_state_mapping_and_bounds() {
        let json = report().to_json();
        for needle in [
            "\"scenario\": \"select-flow\"",
            "\"kind\": \"action\"",
            "\"action\": \"open\"",
            "\"effect\": \"opened\"",
            "\"name\": \"language\"",
            "\"open\": true",
            "\"value\": \"en\"",
            "\"focused\": false",
            "\"width\": 3.00",
            "\"bounds\": {",
        ] {
            assert!(json.contains(needle), "missing {needle} in {json}");
        }
        assert!(json.trim_start().starts_with('{') && json.trim_end().ends_with('}'));
    }

    #[test]
    fn json_escapes_and_renders_capture_nulls() {
        let json = UiTestReport {
            scenario: "quote \" slash \\".to_string(),
            status: "fail".to_string(),
            message: "line\nbreak".to_string(),
            steps: vec![UiStepRecord {
                label: "shot".to_string(),
                kind: StepKind::Capture,
                frame: 9,
                action: None,
                effect: None,
                target: None,
                screenshot: Some("shot.png".to_string()),
                image_size: Some([64, 32]),
            }],
        }
        .to_json();
        assert!(json.contains("\"scenario\": \"quote \\\" slash \\\\\""));
        assert!(json.contains("\"message\": \"line\\nbreak\""));
        assert!(json.contains("\"target\": null"));
        assert!(json.contains("\"image_size\": {\"width\": 64, \"height\": 32}"));
    }
}

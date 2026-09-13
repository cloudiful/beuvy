use crate::action::UiAction;
use crate::selector::UiSelector;
use bevy_remote::{BrpError, error_codes};
use serde::Deserialize;

/// Params for `beuvy/ui/inspect`; `target` is optional and empty means all.
#[derive(Debug, Deserialize)]
pub(crate) struct InspectParams {
    #[serde(default)]
    pub target: Option<UiSelector>,
}

/// Params for `beuvy/ui/snapshot`.
#[derive(Debug, Deserialize)]
pub(crate) struct TargetParams {
    pub target: UiSelector,
}

/// Params for `beuvy/ui/action`.
#[derive(Debug, Deserialize)]
pub(crate) struct ActionParams {
    pub target: UiSelector,
    pub action: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub dx: Option<f32>,
    #[serde(default)]
    pub dy: Option<f32>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

/// Maps the remote action verb onto a [`UiAction`].
///
/// This is the whitelist: unknown verbs are rejected and no verb can write
/// arbitrary components.
pub(crate) fn parse_action(
    action: &str,
    value: Option<String>,
    dx: Option<f32>,
    dy: Option<f32>,
    timeout_ms: Option<u64>,
) -> Result<UiAction, BrpError> {
    match action {
        "activate" => Ok(UiAction::Activate),
        "open" => Ok(UiAction::Open),
        "close" => Ok(UiAction::Close),
        "select" => Ok(UiAction::Select {
            value: require_value(action, value)?,
        }),
        "set_value" => Ok(UiAction::SetValue {
            value: require_value(action, value)?,
        }),
        "type_text" => Ok(UiAction::TypeText {
            text: require_value(action, value)?,
        }),
        "press" => Ok(UiAction::Press {
            key: require_value(action, value)?,
        }),
        "scroll" => Ok(UiAction::Scroll {
            dx: dx.unwrap_or(0.0),
            dy: dy.unwrap_or(0.0),
        }),
        "submit" => Ok(UiAction::Submit),
        "wait_until" => Ok(UiAction::WaitUntil {
            timeout_ms: timeout_ms.unwrap_or(0),
        }),
        other => Err(invalid_params(format!(
            "unsupported beuvy/ui/action `{other}`; whitelist is activate, open, close, select, \
             set_value, type_text, press, scroll, submit, wait_until"
        ))),
    }
}

fn require_value(action: &str, value: Option<String>) -> Result<String, BrpError> {
    value.ok_or_else(|| invalid_params(format!("action `{action}` requires a string `value`")))
}

fn invalid_params(message: String) -> BrpError {
    BrpError {
        code: error_codes::INVALID_PARAMS,
        message,
        data: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitelist_maps_semantic_actions() {
        assert_eq!(
            parse_action("activate", None, None, None, None).unwrap(),
            UiAction::Activate
        );
        assert_eq!(
            parse_action("select", Some("zh".to_string()), None, None, None).unwrap(),
            UiAction::Select {
                value: "zh".to_string()
            }
        );
        assert_eq!(
            parse_action("scroll", None, Some(4.0), Some(-2.0), None).unwrap(),
            UiAction::Scroll { dx: 4.0, dy: -2.0 }
        );
    }

    #[test]
    fn whitelist_rejects_value_less_and_unknown_actions() {
        assert!(parse_action("select", None, None, None, None).is_err());
        assert!(parse_action("mutate_components", None, None, None, None).is_err());
        assert!(parse_action("set_value", None, None, None, None).is_err());
    }
}

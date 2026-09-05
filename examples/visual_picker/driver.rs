//! Semantic driver for the visual smoke runner.
//!
//! Locates picker roots/triggers/panels by stable form `name` values and
//! picker marker components (`DatePickerTrigger`, `TimePickerTrigger`, ...)
//! instead of screen coordinates, then drives open interactions through the
//! same [`ButtonClickMessage`] path the real button observer emits.

use beuvy_components::picker::{
    DatePickerPanel, DatePickerTrigger, TimePickerPanel, TimePickerTrigger,
};
use beuvy_components::{DatePicker, TimePicker};
use beuvy_runtime::button::{Button, ButtonClickMessage};
use bevy::prelude::*;

/// No-interaction baseline; keeps phase 1 behaviour.
pub const SCENARIO_INITIAL: &str = "initial";
/// Opens the trip date picker via its trigger click message.
pub const SCENARIO_DATE_OPEN: &str = "date-open";
/// Opens the trip time picker via its trigger click message.
pub const SCENARIO_TIME_OPEN: &str = "time-open";
/// Reserved for the scenario-matrix phase (not driven yet).
pub const SCENARIO_DATE_SELECT: &str = "date-select";
/// Reserved for the scenario-matrix phase (not driven yet).
pub const SCENARIO_DISABLED: &str = "disabled";
/// Reserved for the scenario-matrix phase (not driven yet).
pub const SCENARIO_SCROLL_THEN_OPEN: &str = "scroll-then-open";

/// Scenarios the runner can drive today.
pub const SUPPORTED_SCENARIOS: &[&str] =
    &[SCENARIO_INITIAL, SCENARIO_DATE_OPEN, SCENARIO_TIME_OPEN];

/// Vocabulary reserved for the next phase; listed in `--help`/errors.
pub const PLANNED_SCENARIOS: &[&str] = &[
    SCENARIO_DATE_SELECT,
    SCENARIO_DISABLED,
    SCENARIO_SCROLL_THEN_OPEN,
];

/// Form name of the trip date picker in the shared demo page.
pub const DATE_PICKER_NAME: &str = "trip-date";
/// Form name of the trip time picker in the shared demo page.
pub const TIME_PICKER_NAME: &str = "trip-time";

/// Upper bound waiting for the declarative tree + picker entities.
pub const MAX_WAIT_FRAMES: u64 = 600;
/// Extra settle frames after a driven click before screenshotting.
pub const POST_DRIVE_SETTLE_FRAMES: u64 = 60;

/// Stable trigger button name for a picker form name.
pub fn trigger_button_name(picker_name: &str) -> String {
    format!("{picker_name}_trigger")
}

/// Human-readable scenario vocabulary for CLI help and errors.
pub fn scenario_help() -> String {
    format!(
        "supported: {} (planned next: {})",
        SUPPORTED_SCENARIOS.join(", "),
        PLANNED_SCENARIOS.join(", ")
    )
}

/// Parsed scenario requested on the CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Initial,
    DateOpen,
    TimeOpen,
}

impl Scenario {
    /// Parses CLI text; planned names fail with a next-phase hint.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            SCENARIO_INITIAL => Ok(Self::Initial),
            SCENARIO_DATE_OPEN => Ok(Self::DateOpen),
            SCENARIO_TIME_OPEN => Ok(Self::TimeOpen),
            SCENARIO_DATE_SELECT | SCENARIO_DISABLED | SCENARIO_SCROLL_THEN_OPEN => Err(format!(
                "scenario '{raw}' is reserved for the next phase; {}",
                scenario_help()
            )),
            _ => Err(format!("unsupported scenario '{raw}'; {}", scenario_help())),
        }
    }

    /// Canonical CLI spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initial => SCENARIO_INITIAL,
            Self::DateOpen => SCENARIO_DATE_OPEN,
            Self::TimeOpen => SCENARIO_TIME_OPEN,
        }
    }

    /// Whether this scenario sends a trigger click.
    pub fn needs_drive(self) -> bool {
        !matches!(self, Self::Initial)
    }
}

/// Tracks waiting/driving for one visual run; kept bounded.
#[derive(Resource, Debug)]
pub struct SemanticDriver {
    /// Requested scenario.
    pub scenario: Scenario,
    /// Picker tree materialized.
    pub ready: bool,
    /// Drive click sent (or no drive needed).
    pub driven: bool,
    /// Frames waited since start (bounded by [`MAX_WAIT_FRAMES`]).
    pub frames_waited: u64,
    /// Visual-run frame when `driven` became true.
    pub drive_frame: u64,
    /// Terminal lookup failure; main preserves artifacts and exits.
    pub error: Option<String>,
}

impl SemanticDriver {
    /// Creates a fresh driver for a scenario.
    pub fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            ready: false,
            driven: false,
            frames_waited: 0,
            drive_frame: 0,
            error: None,
        }
    }
}

/// Waits for picker roots/triggers/panels, then drives one semantic click.
///
/// Uses only stable `name`s and marker components; never screen coordinates.
/// Missing targets become [`SemanticDriver::error`] so the runner can write a
/// fail manifest, keep artifacts, and exit without hanging.
#[allow(clippy::too_many_arguments)]
pub fn tick_semantic_driver(
    mut driver: ResMut<SemanticDriver>,
    mut clicks: MessageWriter<ButtonClickMessage>,
    date_pickers: Query<(Entity, &DatePicker)>,
    time_pickers: Query<(Entity, &TimePicker)>,
    buttons: Query<&Button>,
    date_triggers: Query<&DatePickerTrigger>,
    time_triggers: Query<&TimePickerTrigger>,
    date_panels: Query<&DatePickerPanel>,
    time_panels: Query<&TimePickerPanel>,
) {
    if driver.driven || driver.error.is_some() {
        return;
    }
    driver.frames_waited += 1;

    let date_root = date_pickers
        .iter()
        .find(|(_, picker)| picker.name == DATE_PICKER_NAME)
        .map(|(entity, _)| entity);
    let time_root = time_pickers
        .iter()
        .find(|(_, picker)| picker.name == TIME_PICKER_NAME)
        .map(|(entity, _)| entity);
    let date_ok = date_root.is_some_and(|root| {
        date_pickers.get(root).is_ok_and(|(_, picker)| {
            buttons.get(picker.trigger).is_ok()
                && date_triggers.get(picker.trigger).is_ok()
                && date_panels.get(picker.panel).is_ok()
        })
    });
    let time_ok = time_root.is_some_and(|root| {
        time_pickers.get(root).is_ok_and(|(_, picker)| {
            buttons.get(picker.trigger).is_ok()
                && time_triggers.get(picker.trigger).is_ok()
                && time_panels.get(picker.panel).is_ok()
        })
    });

    if !date_ok || !time_ok {
        if driver.frames_waited >= MAX_WAIT_FRAMES {
            driver.error = Some(format!(
                "semantic target missing after {} frames: date root '{DATE_PICKER_NAME}' ready={date_ok} (date pickers={}), time root '{TIME_PICKER_NAME}' ready={time_ok} (time pickers={}); wanted triggers '{}'/'{}'",
                driver.frames_waited,
                date_pickers.iter().count(),
                time_pickers.iter().count(),
                trigger_button_name(DATE_PICKER_NAME),
                trigger_button_name(TIME_PICKER_NAME),
            ));
        }
        return;
    }
    driver.ready = true;

    if !driver.scenario.needs_drive() {
        driver.driven = true;
        driver.drive_frame = driver.frames_waited;
        return;
    }
    match driver.scenario {
        Scenario::Initial => {
            driver.driven = true;
            driver.drive_frame = driver.frames_waited;
        }
        Scenario::DateOpen => {
            let root = date_root.expect("date readiness implies root");
            let (_, picker) = date_pickers.get(root).expect("date root present");
            let Ok(button) = buttons.get(picker.trigger) else {
                driver.error = Some(format!(
                    "date trigger '{}' lost its Button before driving",
                    trigger_button_name(DATE_PICKER_NAME)
                ));
                return;
            };
            clicks.write(ButtonClickMessage {
                button: button.clone(),
                entity: picker.trigger,
            });
            driver.driven = true;
            driver.drive_frame = driver.frames_waited;
        }
        Scenario::TimeOpen => {
            let root = time_root.expect("time readiness implies root");
            let (_, picker) = time_pickers.get(root).expect("time root present");
            let Ok(button) = buttons.get(picker.trigger) else {
                driver.error = Some(format!(
                    "time trigger '{}' lost its Button before driving",
                    trigger_button_name(TIME_PICKER_NAME)
                ));
                return;
            };
            clicks.write(ButtonClickMessage {
                button: button.clone(),
                entity: picker.trigger,
            });
            driver.driven = true;
            driver.drive_frame = driver.frames_waited;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use beuvy_components::{AddDatePicker, AddTimePicker, PickerPlugin};

    fn headless_picker_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(PickerPlugin);
        app
    }

    fn spawn_trip_pickers(app: &mut App) {
        app.world_mut()
            .spawn(AddDatePicker::new(DATE_PICKER_NAME, "2024-05-06"));
        app.world_mut()
            .spawn(AddTimePicker::new(TIME_PICKER_NAME, "09:30"));
        for _ in 0..12 {
            app.update();
        }
    }

    fn run_driver(app: &mut App, scenario: Scenario) {
        app.insert_resource(SemanticDriver::new(scenario));
        app.add_systems(Update, tick_semantic_driver);
        app.update();
    }

    fn trigger_of(app: &mut App, date: bool) -> Entity {
        if date {
            app.world_mut()
                .query::<(Entity, &DatePicker)>()
                .iter(app.world())
                .find(|(_, p)| p.name == DATE_PICKER_NAME)
                .map(|(_, p)| p.trigger)
                .expect("date trigger")
        } else {
            app.world_mut()
                .query::<(Entity, &TimePicker)>()
                .iter(app.world())
                .find(|(_, p)| p.name == TIME_PICKER_NAME)
                .map(|(_, p)| p.trigger)
                .expect("time trigger")
        }
    }

    #[test]
    fn initial_marks_ready_without_click() {
        let mut app = headless_picker_app();
        spawn_trip_pickers(&mut app);
        run_driver(&mut app, Scenario::Initial);
        let driver = app.world().resource::<SemanticDriver>();
        assert!(driver.ready && driver.driven && driver.error.is_none());
        assert!(
            app.world()
                .resource::<Messages<ButtonClickMessage>>()
                .is_empty()
        );
    }

    #[test]
    fn open_scenarios_click_expected_triggers() {
        for (scenario, is_date) in [(Scenario::DateOpen, true), (Scenario::TimeOpen, false)] {
            let mut app = headless_picker_app();
            spawn_trip_pickers(&mut app);
            let wanted = trigger_of(&mut app, is_date);
            run_driver(&mut app, scenario);
            let driver = app.world().resource::<SemanticDriver>();
            assert!(
                driver.driven && driver.error.is_none(),
                "{scenario:?} must drive"
            );
            assert!(
                app.world()
                    .resource::<Messages<ButtonClickMessage>>()
                    .iter_current_update_messages()
                    .any(|c| c.entity == wanted)
            );
        }
    }

    #[test]
    fn missing_target_reports_error_without_hanging() {
        let mut app = headless_picker_app();
        app.update();
        app.update();
        let mut pending = SemanticDriver::new(Scenario::DateOpen);
        pending.frames_waited = MAX_WAIT_FRAMES - 1;
        app.insert_resource(pending);
        app.add_systems(Update, tick_semantic_driver);
        app.update();
        let driver = app.world().resource::<SemanticDriver>();
        assert!(!driver.driven);
        let error = driver.error.clone().expect("missing target must error");
        assert!(error.contains(DATE_PICKER_NAME) && error.contains("frames"));
    }

    #[test]
    fn parses_supported_scenarios() {
        assert_eq!(Scenario::parse("initial"), Ok(Scenario::Initial));
        assert_eq!(Scenario::parse("date-open"), Ok(Scenario::DateOpen));
        assert_eq!(Scenario::parse("time-open"), Ok(Scenario::TimeOpen));
        assert!(!Scenario::Initial.needs_drive());
        assert!(Scenario::DateOpen.needs_drive());
        assert_eq!(Scenario::DateOpen.as_str(), "date-open");
    }

    #[test]
    fn rejects_unknown_and_planned_with_vocabulary() {
        for raw in ["bogus", "date-select", "disabled", "scroll-then-open"] {
            let err = Scenario::parse(raw).expect_err("should reject");
            assert!(err.contains(raw), "error should name '{raw}'");
            assert!(err.contains("initial"), "error should list vocabulary");
        }
    }

    #[test]
    fn trigger_names_follow_stable_convention() {
        assert_eq!(trigger_button_name("trip-date"), "trip-date_trigger");
        assert_eq!(trigger_button_name("trip-time"), "trip-time_trigger");
    }

    #[test]
    fn help_lists_current_and_planned() {
        let help = scenario_help();
        for name in SUPPORTED_SCENARIOS.iter().chain(PLANNED_SCENARIOS.iter()) {
            assert!(help.contains(name), "help should mention {name}");
        }
    }
}

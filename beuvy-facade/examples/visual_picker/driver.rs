//! Semantic driver: stable names/markers plus message path, no coordinates.
use beuvy_components::picker::{
    DatePickerDayButton, DatePickerPanel, DatePickerTrigger, TimePickerPanel, TimePickerStepButton,
    TimePickerTrigger, date_for_cell,
};
use beuvy_components::{DatePicker, TimePicker};
use beuvy_runtime::button::{Button, ButtonClickMessage, DisabledButton};
use bevy::prelude::*;
pub const SCENARIO_INITIAL: &str = "initial";
pub const SCENARIO_DATE_OPEN: &str = "date-open";
pub const SCENARIO_DATE_SELECT: &str = "date-select";
pub const SCENARIO_TIME_OPEN: &str = "time-open";
pub const SCENARIO_DISABLED: &str = "disabled";
pub const SCENARIO_SCROLL_THEN_OPEN: &str = "scroll-then-open";
pub const SCENARIO_SELECT_FLOW: &str = "select-flow";
pub const SUPPORTED_SCENARIOS: &[&str] = &[
    SCENARIO_INITIAL,
    SCENARIO_DATE_OPEN,
    SCENARIO_DATE_SELECT,
    SCENARIO_TIME_OPEN,
    SCENARIO_DISABLED,
    SCENARIO_SCROLL_THEN_OPEN,
    SCENARIO_SELECT_FLOW,
];
pub const DATE_PICKER_NAME: &str = "trip-date";
pub const TIME_PICKER_NAME: &str = "trip-time";
pub const DISABLED_PICKER_NAME: &str = "return-date";
pub const MAX_WAIT_FRAMES: u64 = 600;
pub const POST_DRIVE_SETTLE_FRAMES: u64 = 60;
#[allow(dead_code)]
pub fn trigger_button_name(picker_name: &str) -> String {
    format!("{picker_name}_trigger")
}
pub fn scenario_help() -> String {
    format!("supported: {}", SUPPORTED_SCENARIOS.join(", "))
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Initial,
    DateOpen,
    DateSelect,
    TimeOpen,
    Disabled,
    ScrollThenOpen,
    SelectFlow,
}
impl Scenario {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            SCENARIO_INITIAL => Ok(Self::Initial),
            SCENARIO_DATE_OPEN => Ok(Self::DateOpen),
            SCENARIO_DATE_SELECT => Ok(Self::DateSelect),
            SCENARIO_TIME_OPEN => Ok(Self::TimeOpen),
            SCENARIO_DISABLED => Ok(Self::Disabled),
            SCENARIO_SCROLL_THEN_OPEN => Ok(Self::ScrollThenOpen),
            SCENARIO_SELECT_FLOW => Ok(Self::SelectFlow),
            _ => Err(format!("unsupported scenario '{raw}'; {}", scenario_help())),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initial => SCENARIO_INITIAL,
            Self::DateOpen => SCENARIO_DATE_OPEN,
            Self::DateSelect => SCENARIO_DATE_SELECT,
            Self::TimeOpen => SCENARIO_TIME_OPEN,
            Self::Disabled => SCENARIO_DISABLED,
            Self::ScrollThenOpen => SCENARIO_SCROLL_THEN_OPEN,
            Self::SelectFlow => SCENARIO_SELECT_FLOW,
        }
    }
    #[allow(dead_code)]
    pub fn needs_drive(self) -> bool {
        !matches!(self, Self::Initial | Self::Disabled | Self::SelectFlow)
    }
}
#[derive(Resource, Debug)]
pub struct SemanticDriver {
    pub scenario: Scenario,
    pub ready: bool,
    pub driven: bool,
    pub frames_waited: u64,
    pub drive_frame: u64,
    pub stage: u8,
    pub scrolled: bool,
    pub error: Option<String>,
}
impl SemanticDriver {
    pub fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            ready: false,
            driven: false,
            frames_waited: 0,
            drive_frame: 0,
            stage: 0,
            scrolled: false,
            error: None,
        }
    }
}
fn emit(
    clicks: &mut MessageWriter<ButtonClickMessage>,
    buttons: &Query<&Button>,
    entity: Entity,
) -> Result<(), String> {
    let Ok(button) = buttons.get(entity) else {
        return Err("trigger lost Button before driving".to_string());
    };
    clicks.write(ButtonClickMessage {
        button: button.clone(),
        entity,
    });
    Ok(())
}
fn enabled_day(
    pickers: &Query<(Entity, &DatePicker)>,
    days: &Query<(Entity, &DatePickerDayButton, Has<DisabledButton>)>,
    root: Entity,
) -> Option<Entity> {
    let (_, picker) = pickers.get(root).ok()?;
    let mut best: Option<(u8, Entity)> = None;
    for (entity, marker, disabled) in days {
        if marker.picker != root || disabled {
            continue;
        }
        let date = date_for_cell(picker.visible_month, marker.cell)?;
        if !picker.range.contains(date) || date == picker.value {
            continue;
        }
        if best.is_none_or(|(cell, _)| marker.cell < cell) {
            best = Some((marker.cell, entity));
        }
    }
    best.map(|(_, entity)| entity)
}
fn enabled_step(
    pickers: &Query<(Entity, &TimePicker)>,
    steps: &Query<(Entity, &TimePickerStepButton, Has<DisabledButton>)>,
    root: Entity,
) -> Option<Entity> {
    let mut best: Option<(u8, Entity)> = None;
    for (entity, marker, disabled) in steps {
        if marker.picker != root || disabled {
            continue;
        }
        let score = if marker.delta > 0 { 0 } else { 1 };
        if best.is_none_or(|(prior, _)| score < prior) {
            best = Some((score, entity));
        }
    }
    pickers.get(root).ok()?;
    best.map(|(_, entity)| entity)
}
/// Waits for picker tree, then drives semantic clicks (never coordinates).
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
    days: Query<(Entity, &DatePickerDayButton, Has<DisabledButton>)>,
    steps: Query<(Entity, &TimePickerStepButton, Has<DisabledButton>)>,
    disabled: Query<Has<DisabledButton>>,
    mut scrolls: Query<&mut ScrollPosition>,
) {
    if driver.driven || driver.error.is_some() {
        return;
    }
    driver.frames_waited += 1;
    let date_root = date_pickers
        .iter()
        .find(|(_, p)| p.name == DATE_PICKER_NAME)
        .map(|(e, _)| e);
    let time_root = time_pickers
        .iter()
        .find(|(_, p)| p.name == TIME_PICKER_NAME)
        .map(|(e, _)| e);
    let date_ok = date_root.is_some_and(|root| {
        date_pickers.get(root).is_ok_and(|(_, p)| {
            buttons.get(p.trigger).is_ok()
                && date_triggers.get(p.trigger).is_ok()
                && date_panels.get(p.panel).is_ok()
        })
    });
    let time_ok = time_root.is_some_and(|root| {
        time_pickers.get(root).is_ok_and(|(_, p)| {
            buttons.get(p.trigger).is_ok()
                && time_triggers.get(p.trigger).is_ok()
                && time_panels.get(p.panel).is_ok()
        })
    });
    if !date_ok || !time_ok {
        if driver.frames_waited >= MAX_WAIT_FRAMES {
            driver.error = Some(format!(
                "target missing after {} frames: date={date_ok} time={time_ok}",
                driver.frames_waited
            ));
        }
        return;
    }
    driver.ready = true;
    let date_root = date_root.expect("ready date");
    let time_root = time_root.expect("ready time");
    let date_trigger = date_pickers.get(date_root).expect("date").1.trigger;
    let time_trigger = time_pickers.get(time_root).expect("time").1.trigger;
    let date_open = date_pickers.get(date_root).expect("date").1.open;
    let time_open = time_pickers.get(time_root).expect("time").1.open;
    match driver.scenario {
        Scenario::Initial => {
            driver.driven = true;
            driver.drive_frame = driver.frames_waited;
        }
        Scenario::DateOpen => {
            if driver.stage == 0 {
                if emit(&mut clicks, &buttons, date_trigger).is_ok() {
                    driver.stage = 1;
                    driver.driven = true;
                    driver.drive_frame = driver.frames_waited;
                } else {
                    driver.error = Some("date-open emit failed".to_string());
                }
            }
        }
        Scenario::DateSelect => {
            if driver.stage == 0 {
                if emit(&mut clicks, &buttons, date_trigger).is_err() {
                    driver.error = Some("date-select open failed".to_string());
                } else {
                    driver.stage = 1;
                }
            } else if driver.stage == 1 && date_open {
                match enabled_day(&date_pickers, &days, date_root) {
                    Some(day) => match emit(&mut clicks, &buttons, day) {
                        Ok(()) => {
                            driver.stage = 2;
                            driver.driven = true;
                            driver.drive_frame = driver.frames_waited;
                        }
                        Err(e) => driver.error = Some(e),
                    },
                    None => driver.error = Some("date-select: no enabled day".to_string()),
                }
            }
        }
        Scenario::TimeOpen => {
            if driver.stage == 0 {
                if emit(&mut clicks, &buttons, time_trigger).is_err() {
                    driver.error = Some("time-open open failed".to_string());
                } else {
                    driver.stage = 1;
                }
            } else if driver.stage == 1 && time_open {
                match enabled_step(&time_pickers, &steps, time_root) {
                    Some(step) => match emit(&mut clicks, &buttons, step) {
                        Ok(()) => {
                            driver.stage = 2;
                            driver.driven = true;
                            driver.drive_frame = driver.frames_waited;
                        }
                        Err(e) => driver.error = Some(e),
                    },
                    None => driver.error = Some("time-open: no enabled step".to_string()),
                }
            }
        }
        Scenario::Disabled => {
            let Some(root) = date_pickers
                .iter()
                .find(|(_, p)| p.name == DISABLED_PICKER_NAME)
                .map(|(e, _)| e)
            else {
                if driver.frames_waited >= MAX_WAIT_FRAMES {
                    driver.error = Some("disabled: return-date missing".to_string());
                }
                return;
            };
            let picker = date_pickers.get(root).expect("disabled").1.clone();
            if !disabled.get(picker.trigger).unwrap_or(false)
                || !disabled.get(root).unwrap_or(false)
            {
                if driver.frames_waited >= MAX_WAIT_FRAMES {
                    driver.error = Some("disabled: lacks DisabledButton".to_string());
                }
                return;
            }
            if picker.open {
                driver.error = Some("disabled must stay closed".to_string());
                return;
            }
            driver.driven = true;
            driver.drive_frame = driver.frames_waited;
        }
        Scenario::ScrollThenOpen => {
            if driver.stage == 0 {
                let mut touched = false;
                for mut pos in &mut scrolls {
                    touched = true;
                    if pos.0.y.abs() < 0.5 {
                        pos.0.y = 80.0;
                    }
                }
                if !touched {
                    return;
                }
                driver.scrolled = true;
                driver.stage = 1;
            } else if driver.stage == 1 && emit(&mut clicks, &buttons, date_trigger).is_ok() {
                driver.stage = 2;
                driver.driven = true;
                driver.drive_frame = driver.frames_waited;
            } else if driver.stage == 1 {
                driver.error = Some("scroll-then-open emit failed".to_string());
            }
        }
        // `select-flow` runs through the semantic testkit, never this driver.
        Scenario::SelectFlow => {}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use beuvy_components::{AddDatePicker, AddTimePicker, PickerPlugin};
    use beuvy_runtime::button::DisabledButton;
    fn tapp() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(PickerPlugin);
        app
    }
    fn spawn(app: &mut App) {
        app.world_mut()
            .spawn(AddDatePicker::new(DATE_PICKER_NAME, "2024-05-06"));
        app.world_mut()
            .spawn(AddTimePicker::new(TIME_PICKER_NAME, "09:30"));
        for _ in 0..12 {
            app.update();
        }
    }
    fn drive(app: &mut App, scenario: Scenario, ticks: usize) {
        app.insert_resource(SemanticDriver::new(scenario));
        app.add_systems(Update, tick_semantic_driver);
        for _ in 0..ticks {
            app.update();
        }
    }
    fn trigger(app: &mut App, date: bool) -> Entity {
        if date {
            app.world_mut()
                .query::<(Entity, &DatePicker)>()
                .iter(app.world())
                .find(|(_, p)| p.name == DATE_PICKER_NAME)
                .map(|(_, p)| p.trigger)
                .expect("date")
        } else {
            app.world_mut()
                .query::<(Entity, &TimePicker)>()
                .iter(app.world())
                .find(|(_, p)| p.name == TIME_PICKER_NAME)
                .map(|(_, p)| p.trigger)
                .expect("time")
        }
    }
    #[test]
    fn initial_ready_without_click() {
        let mut app = tapp();
        spawn(&mut app);
        drive(&mut app, Scenario::Initial, 1);
        let driver = app.world().resource::<SemanticDriver>();
        assert!(driver.ready && driver.driven && driver.error.is_none());
        assert!(
            app.world()
                .resource::<Messages<ButtonClickMessage>>()
                .is_empty()
        );
    }
    #[test]
    fn open_and_scroll_click_triggers() {
        for (scenario, ticks) in [(Scenario::DateOpen, 1), (Scenario::ScrollThenOpen, 2)] {
            let mut app = tapp();
            spawn(&mut app);
            if scenario == Scenario::ScrollThenOpen {
                app.world_mut().spawn(ScrollPosition(Vec2::ZERO));
            }
            let wanted = trigger(&mut app, true);
            drive(&mut app, scenario, ticks);
            let driver = app.world().resource::<SemanticDriver>();
            assert!(driver.driven && driver.error.is_none(), "{scenario:?}");
            assert!(
                app.world()
                    .resource::<Messages<ButtonClickMessage>>()
                    .iter_current_update_messages()
                    .any(|c| c.entity == wanted)
            );
            if scenario == Scenario::ScrollThenOpen {
                assert!(driver.scrolled);
            }
        }
    }
    #[test]
    fn select_and_step_change_values() {
        let mut app = tapp();
        spawn(&mut app);
        drive(&mut app, Scenario::DateSelect, 1);
        for _ in 0..16 {
            app.update();
        }
        let root = app
            .world_mut()
            .query::<(Entity, &DatePicker)>()
            .iter(app.world())
            .find(|(_, p)| p.name == DATE_PICKER_NAME)
            .map(|(e, _)| e)
            .expect("date");
        assert_ne!(
            app.world()
                .get::<DatePicker>(root)
                .expect("p")
                .value
                .to_iso(),
            "2024-05-06"
        );
        let mut app = tapp();
        spawn(&mut app);
        drive(&mut app, Scenario::TimeOpen, 1);
        for _ in 0..16 {
            app.update();
        }
        let root = app
            .world_mut()
            .query::<(Entity, &TimePicker)>()
            .iter(app.world())
            .find(|(_, p)| p.name == TIME_PICKER_NAME)
            .map(|(e, _)| e)
            .expect("time");
        assert_ne!(
            app.world()
                .get::<TimePicker>(root)
                .expect("p")
                .value
                .to_iso(),
            "09:30"
        );
    }
    #[test]
    fn disabled_stays_closed_and_missing_errors() {
        let mut app = tapp();
        spawn(&mut app);
        let root = app
            .world_mut()
            .spawn(AddDatePicker::new(DISABLED_PICKER_NAME, "2024-06-01"))
            .id();
        for _ in 0..12 {
            app.update();
        }
        let trigger = app.world().get::<DatePicker>(root).expect("p").trigger;
        app.world_mut().entity_mut(root).insert(DisabledButton);
        app.world_mut().entity_mut(trigger).insert(DisabledButton);
        drive(&mut app, Scenario::Disabled, 2);
        let driver = app.world().resource::<SemanticDriver>();
        assert!(driver.driven && driver.error.is_none());
        assert!(!app.world().get::<DatePicker>(root).expect("p").open);
        let mut app = tapp();
        app.update();
        let mut pending = SemanticDriver::new(Scenario::DateOpen);
        pending.frames_waited = MAX_WAIT_FRAMES - 1;
        app.insert_resource(pending);
        app.add_systems(Update, tick_semantic_driver);
        app.update();
        assert!(app.world().resource::<SemanticDriver>().error.is_some());
    }
    #[test]
    fn parses_all_and_help() {
        for (raw, want) in [
            ("initial", Scenario::Initial),
            ("date-open", Scenario::DateOpen),
            ("date-select", Scenario::DateSelect),
            ("time-open", Scenario::TimeOpen),
            ("disabled", Scenario::Disabled),
            ("scroll-then-open", Scenario::ScrollThenOpen),
            ("select-flow", Scenario::SelectFlow),
        ] {
            assert_eq!(Scenario::parse(raw), Ok(want));
            assert_eq!(want.as_str(), raw);
        }
        assert!(Scenario::parse("bogus").is_err());
        assert!(!Scenario::Initial.needs_drive() && !Scenario::Disabled.needs_drive());
        assert!(Scenario::DateOpen.needs_drive());
        assert_eq!(trigger_button_name("trip-date"), "trip-date_trigger");
        for name in SUPPORTED_SCENARIOS {
            assert!(scenario_help().contains(name));
        }
    }
}

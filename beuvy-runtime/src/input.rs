mod build;
mod clipboard;
mod edit;
mod range;
mod range_geometry;
#[cfg(test)]
mod range_tests;
mod state;
mod text;
mod text_engine;
mod value;

pub use text::{set_input_disabled, set_input_value};

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::window::Ime;

pub(crate) use clipboard::InputClipboard;
pub use clipboard::UndoStack;
pub use edit::{PreeditState, SelectionDirection, TextEditState};
pub(crate) use text_engine::InputTextEngine;

pub struct InputPlugin;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputSet {
    Build,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputType {
    #[default]
    Text,
    Textarea,
    Number,
    Range,
    Checkbox,
    Radio,
    Password,
}

/// Declarative request to materialize an input field using the active UI theme.
#[derive(Component, Debug, Clone)]
pub struct AddInput {
    pub name: String,
    pub input_type: InputType,
    pub value: String,
    pub checked: bool,
    pub placeholder: String,
    pub size_chars: Option<usize>,
    pub rows: Option<usize>,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub step: Option<f32>,
    pub class: Option<String>,
    pub text_class: Option<String>,
    pub disabled: bool,
}

impl Default for AddInput {
    fn default() -> Self {
        Self {
            name: String::new(),
            input_type: InputType::Text,
            value: String::new(),
            checked: false,
            placeholder: String::new(),
            size_chars: None,
            rows: None,
            min: None,
            max: None,
            step: None,
            class: None,
            text_class: None,
            disabled: false,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct InputField {
    pub name: String,
    pub input_type: InputType,
    pub checked: bool,
    pub placeholder: String,
    pub viewport_entity: Option<Entity>,
    pub text_entity: Option<Entity>,
    pub selection_entity: Option<Entity>,
    pub caret_entity: Option<Entity>,
    pub edit_state: TextEditState,
    pub initial_value: String,
    pub initial_checked: bool,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub step: Option<f32>,
    pub caret_blink_resume_at: f64,
    pub preferred_caret_x: Option<f32>,
    pub undo_stack: UndoStack,
}

impl InputField {
    pub fn submitted_value(&self) -> String {
        match self.input_type {
            InputType::Checkbox => self.checked.to_string(),
            InputType::Radio => self.value().to_string(),
            _ => self.value().to_string(),
        }
    }
}

#[derive(Component, Debug, Clone)]
pub(crate) struct RangeState {
    pub track: Entity,
    pub fill: Entity,
    pub thumb: Entity,
}

impl InputField {
    pub fn value(&self) -> &str {
        self.edit_state.committed()
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        self.edit_state.set_text(value);
    }

    pub fn numeric_value(&self) -> Option<f32> {
        value::parse_number_buffer(self.value())
    }

    pub fn is_multiline(&self) -> bool {
        matches!(self.input_type, InputType::Textarea)
    }

    pub fn is_text_like(&self) -> bool {
        matches!(
            self.input_type,
            InputType::Text
                | InputType::Textarea
                | InputType::Number
                | InputType::Range
                | InputType::Password
        )
    }

    pub fn is_checkable(&self) -> bool {
        matches!(self.input_type, InputType::Checkbox | InputType::Radio)
    }
    pub fn is_toggle(&self) -> bool {
        matches!(self.input_type, InputType::Checkbox | InputType::Radio)
    }

    pub fn reset(&mut self) {
        self.edit_state.set_text(self.initial_value.clone());
        self.checked = self.initial_checked;
    }
    pub fn step_by(&mut self, direction: f32) -> Option<String> {
        if !matches!(self.input_type, InputType::Number | InputType::Range) || direction == 0.0 {
            return None;
        }
        let current = self
            .numeric_value()
            .unwrap_or_else(|| self.min.unwrap_or(0.0));
        let step = self.step.unwrap_or(1.0);
        let next = value::snap_numeric_value(
            current + step * direction.signum(),
            self.min,
            self.max,
            self.step,
        );
        let next_value = value::format_numeric_value(next, self.step);
        if self.value() == next_value {
            return None;
        }
        self.set_value(next_value.clone());
        Some(next_value)
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct InputText;

#[allow(dead_code)]
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct InputIndicator;

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct InputViewport;

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct DisabledInput;

#[derive(Component, Debug, Clone, Copy)]
pub struct InputSelection;

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct InputSelectionSegment;

#[derive(Resource, Debug, Default)]
pub(crate) struct SelectionSegmentPool {
    pub available: usize,
    pub max_needed: usize,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct InputCaret;

#[allow(dead_code)]
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct InputCheckRoot;

#[derive(Component, Debug, Clone, Copy)]
pub struct InputCursorPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct InputScrollOffset {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct InputClickState {
    pub last_click_time: f64,
    pub click_count: u8,
    pub last_click_position: Option<Vec2>,
}

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct RangeTrack {
    pub input: Entity,
}

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct RangeFill;

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct RangeThumb;

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ToggleIndicator;

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ToggleFill;

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct CheckboxMark;

#[derive(Message, Debug, Clone)]
pub struct InputValueChangedMessage {
    pub entity: Entity,
    pub name: String,
    pub value: String,
    pub runtime_value: InputRuntimeValue,
}

#[derive(Message, Debug, Clone)]
pub struct InputSubmitMessage {
    pub entity: Entity,
    pub name: String,
}

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<InputValueChangedMessage>()
            .add_message::<InputSubmitMessage>()
            .add_message::<KeyboardInput>()
            .add_message::<Ime>()
            .add_message::<Pointer<Click>>()
            .init_resource::<InputFocus>()
            .init_resource::<SelectionSegmentPool>()
            .init_resource::<InputTextEngine>()
            .insert_non_send(InputClipboard::new())
            .add_systems(
                Update,
                (
                    build::add_input.in_set(InputSet::Build),
                    build::sync_toggle_visuals,
                    state::sync_radio_groups,
                    state::clear_input_focus_on_foreign_click,
                    state::sync_input_focus_visuals,
                    range::sync_range_visuals,
                ),
            )
            .add_systems(
                Update,
                (
                    state::handle_keyboard_input,
                    state::handle_ime_input,
                    state::sync_input_ime_state,
                ),
            )
            .add_systems(
                PostUpdate,
                state::sync_input_edit_visuals.after(UiSystems::PostLayout),
            );
    }
}

fn active_input_entity(
    input_focus: &InputFocus,
    fields: &Query<(), With<InputField>>,
) -> Option<Entity> {
    input_focus.get().filter(|entity| fields.contains(*entity))
}

fn set_input_focus(input_focus: &mut InputFocus, entity: Entity) {
    input_focus.set(entity, FocusCause::Navigated);
}

fn clear_input_focus(input_focus: &mut InputFocus) {
    input_focus.clear();
}

pub(crate) fn push_value_changed(
    value_changed: &mut MessageWriter<InputValueChangedMessage>,
    entity: Entity,
    field: &InputField,
) {
    value_changed.write(InputValueChangedMessage {
        entity,
        name: field.name.clone(),
        value: field.value().to_string(),
        runtime_value: input_runtime_value(field),
    });
}

pub(crate) fn push_range_value_changed(
    value_changed: &mut MessageWriter<InputValueChangedMessage>,
    entity: Entity,
    name: &str,
    value: String,
) {
    let runtime_value = value
        .parse::<f64>()
        .map(InputRuntimeValue::Number)
        .unwrap_or_else(|_| InputRuntimeValue::Text(value.clone()));
    value_changed.write(InputValueChangedMessage {
        entity,
        name: name.to_string(),
        value,
        runtime_value,
    });
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputRuntimeValue {
    Text(String),
    Bool(bool),
    Number(f64),
}

pub(crate) fn input_runtime_value(field: &InputField) -> InputRuntimeValue {
    match field.input_type {
        InputType::Checkbox => InputRuntimeValue::Bool(field.checked),
        InputType::Radio => InputRuntimeValue::Text(field.value().to_string()),
        InputType::Number | InputType::Range => field
            .numeric_value()
            .map(|value| InputRuntimeValue::Number(value as f64))
            .unwrap_or_else(|| InputRuntimeValue::Text(field.value().to_string())),
        InputType::Text | InputType::Textarea | InputType::Password => {
            InputRuntimeValue::Text(field.value().to_string())
        }
    }
}

fn is_printable_char(chr: char) -> bool {
    let is_in_private_use_area = ('\u{e000}'..='\u{f8ff}').contains(&chr);
    !chr.is_control() && !is_in_private_use_area
}

fn key_is_submit(key: &Key) -> bool {
    matches!(key, Key::Enter)
}

fn sync_window_ime(primary_window: &mut Window, enabled: bool, position: Vec2) {
    primary_window.ime_enabled = enabled;
    primary_window.ime_position = position;
}

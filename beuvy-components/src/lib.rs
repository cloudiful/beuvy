//! `beuvy-components`: high-level composite components.
//!
//! Dependency direction is `beuvy-runtime <- beuvy-components`.
//!
//! - `beuvy-runtime` owns low-level Bevy primitives, control builders,
//!   input/focus/scroll handling, themes, and utilities.
//! - `beuvy-components` owns higher-level composite domains: strict
//!   date/time values plus the runtime-backed date/time picker foundation.
//!   It must not depend on `bevy` (the declarative layer) beyond the shared
//!   workspace `bevy`/`beuvy-runtime`; never the reverse.
//!
//! ## Modules
//!
//! - [`date`]: [`DateValue`](date::DateValue), a strict calendar date.
//! - [`time`]: [`TimeValue`](time::TimeValue), a strict 24-hour wall-clock time.
//! - [`calendar`]: [`CalendarMonth`](calendar::CalendarMonth),
//!   [`Weekday`](calendar::Weekday), and [`DateRange`](calendar::DateRange).
//! - [`time_range`]: [`TimeRange`](time_range::TimeRange) and
//!   [`TimeStep`](time_range::TimeStep).
//! - [`picker`]: [`AddDatePicker`](picker::AddDatePicker),
//!   [`AddTimePicker`](picker::AddTimePicker), typed [`DatePicker`](picker::DatePicker) /
//!   [`TimePicker`](picker::TimePicker) state, value-changed messages, and
//!   [`PickerPlugin`](picker::PickerPlugin) (`DatePickerPlugin` /
//!   `TimePickerPlugin` for single surfaces).
//!
//! Pickers reuse `CalendarMonth` Monday-first 6x7 grids and `TimeRange` /
//! `TimeStep` clamping; there is no datetime aggregation, timezone, 12-hour,
//! or declarative parser here.

pub mod calendar;
pub mod controls;
pub mod date;
pub mod floating;
pub mod picker;
pub mod progress;
pub mod time;
pub mod time_range;
pub mod virtual_view;
pub use virtual_view::{VirtualGrid, VirtualList, VirtualWindow};

pub use calendar::{CalendarError, CalendarMonth, DateRange, Weekday};
pub use date::{DateError, DateValue};
pub use picker::{
    AddDatePicker, AddTimePicker, DatePicker, DatePickerValueChangedMessage, PickerPlugin,
    TimePicker, TimePickerValueChangedMessage,
};
pub use picker::{DatePickerGrid, DatePickerHeader, DatePickerPlugin, TimePickerPlugin};
pub use progress::{Progress, ProgressFill, ProgressPlugin, ProgressSet, ProgressTone};
pub use time::{TimeError, TimeValue};
pub use time_range::{TimeRange, TimeRangeError, TimeStep, TimeStepError};

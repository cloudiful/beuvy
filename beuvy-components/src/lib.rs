//! `beuvy-components`: high-level composite components domain foundation.
//!
//! Dependency direction is `beuvy-runtime <- beuvy-components`.
//!
//! - `beuvy-runtime` owns low-level Bevy primitives, control builders,
//!   input/focus/scroll handling, themes, and utilities.
//! - `beuvy-components` owns higher-level composite component domains
//!   (date picker, time picker, and datetime picker value types and,
//!   in later phases, their composite UI). It must not depend on `beuvy`
//!   (the declarative HTML/Vue-like layer), so there is no dependency cycle.
//!   If `beuvy` integrates these components later, only `beuvy ->
//!   beuvy-components` is allowed, never the reverse.
//!
//! This foundation phase ships only pure-`std` value types with strict
//! validation and ISO formatting. It intentionally does not depend on
//! `beuvy-runtime` yet; the runtime-backed picker UI arrives in a later
//! phase. There is no Bevy, `parley`, `cosmic-text`, `arboard`, or `chrono`
//! dependency here.
//!
//! ## Modules
//!
//! - [`date`]: [`DateValue`](date::DateValue), a strict calendar date.
//! - [`time`]: [`TimeValue`](time::TimeValue), a strict 24-hour wall-clock time.
//!
//! Both value types are `Copy`, comparable, and round-trip through their
//! canonical ISO strings.

pub mod date;
pub mod time;

pub use date::{DateError, DateValue};
pub use time::{TimeError, TimeValue};

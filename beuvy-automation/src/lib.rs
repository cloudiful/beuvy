//! In-process semantic UI automation foundation for Beuvy.
//!
//! Phase 1 is intentionally network-free. Callers address UI through a
//! [`UiSelector`] (Vue-style `ref`, `UiTestId` tag, semantic role, or control
//! name) instead of raw screen coordinates or `Entity` handles. A [`UiHandle`]
//! turns method calls into [`UiActionRequest`] messages; [`UiAutomationPlugin`]
//! resolves them against [`UiRefRegistry`] and applies them through the
//! existing `beuvy-runtime` component and message contracts. Read-only state is
//! exposed through [`UiSnapshot`].
//!
//! [`DeclarativeResolvedRef`](beuvy_declarative::DeclarativeResolvedRef) remains the source
//! of truth for declarative `ref` bindings; this crate only consumes it.

#![allow(clippy::type_complexity)]

mod action;
mod apply;
mod handle;
mod lookup;
mod plugin;
mod registry;
mod selector;
mod snapshot;

pub use action::{UiAction, UiActionJournal, UiActionRecord, UiActionRequest, UiEffect};
pub use handle::UiHandle;
pub use plugin::UiAutomationPlugin;
pub use registry::{UiRefEntry, UiRefRegistry, UiTestId};
pub use selector::UiSelector;
pub use snapshot::{UiBounds, UiSnapshot};

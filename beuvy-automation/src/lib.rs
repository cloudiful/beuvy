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
//!
//! The optional `automation` feature (also pulled in by `devtools`) adds the
//! [`brp`] module: a localhost-only BRP/HTTP debug surface that exposes the
//! semantic selector, action, and snapshot APIs remotely. Without that feature
//! this crate stays fully in-process and network-free.

#![allow(clippy::type_complexity)]

mod action;
mod apply;
#[cfg(feature = "automation")]
pub mod brp;
mod handle;
mod lookup;
mod plugin;
mod registry;
mod selector;
mod snapshot;
pub mod testing;

pub use action::{UiAction, UiActionJournal, UiActionRecord, UiActionRequest, UiEffect};
pub use handle::UiHandle;
pub use plugin::{UiAutomationPlugin, UiFrameCounter};
pub use registry::{UiRefEntry, UiRefRegistry, UiTestId};
pub use selector::UiSelector;
pub use snapshot::{UiBounds, UiSnapshot};

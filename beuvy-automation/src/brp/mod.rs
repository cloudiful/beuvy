//! Localhost-only BRP/HTTP debug surface for semantic UI automation.
//!
//! [`BeuvyBrpPlugin`] registers the `beuvy/ui/*` methods into the app's BRP
//! [`RemoteMethods`] resource and denies the built-in BRP verbs that write
//! arbitrary ECS state, so remote clients can read structured snapshots and
//! drive whitelisted [`UiAction`](crate::UiAction)s but cannot mutate
//! components directly.
//!
//! Transport stays explicit at the call site: add [`RemotePlugin`] and a
//! [`RemoteHttpPlugin`] bound to `127.0.0.1` (never `0.0.0.0`), optionally
//! alongside [`BrpExtrasPlugin`] for screenshot, keyboard, and diagnostics
//! verbs. The `automation`/`devtools` feature gates this whole module.
//!
//! Methods:
//! - `beuvy/ui/inspect` — list resolvable targets, optional `target` filter.
//! - `beuvy/ui/action` — `{ target, action, value? }`, `action` is whitelisted.
//! - `beuvy/ui/snapshot` — structured read-only state for `{ target }`.
//! - `beuvy/ui/tree` — one snapshot per registered target plus `skipped` count.
//! - `beuvy/ui/screenshot` — alias of `brp_extras/screenshot` when the extras
//!   plugin is present; screenshot capture itself is never reimplemented here.
//!
//! `beuvy/ui/watch` is intentionally deferred: the semantic snapshot is a
//! pull-based read and BRP watching would require change detection per target.

mod action;
mod inspect;
mod params;
mod plugin;
mod snapshot;
mod tree;

pub use bevy_brp_extras::BrpExtrasPlugin;
pub use bevy_remote::http::RemoteHttpPlugin;
pub use bevy_remote::{RemoteMethods, RemotePlugin};
pub use plugin::BeuvyBrpPlugin;

/// Default localhost port for the BRP debug transport.
pub const BRP_PORT: u16 = 15702;

/// BRP HTTP transport bound to `127.0.0.1:[BRP_PORT]`.
///
/// There is deliberately no variant that binds `0.0.0.0`; the debug surface is
/// loopback-only.
pub fn localhost_http_plugin() -> RemoteHttpPlugin {
    RemoteHttpPlugin::default()
        .with_address(std::net::Ipv4Addr::LOCALHOST)
        .with_port(BRP_PORT)
}

/// BRP method listing resolvable automation targets.
pub const UI_INSPECT_METHOD: &str = "beuvy/ui/inspect";
/// BRP method applying one whitelisted semantic action to a target.
pub const UI_ACTION_METHOD: &str = "beuvy/ui/action";
/// BRP method returning the structured snapshot of a target.
pub const UI_SNAPSHOT_METHOD: &str = "beuvy/ui/snapshot";
/// BRP method returning one snapshot per registered target plus `skipped` count.
pub const UI_TREE_METHOD: &str = "beuvy/ui/tree";
/// BRP alias method for the reused `brp_extras/screenshot` verb.
pub const UI_SCREENSHOT_METHOD: &str = "beuvy/ui/screenshot";

pub(crate) const EXTRAS_SCREENSHOT_METHOD: &str = "brp_extras/screenshot";

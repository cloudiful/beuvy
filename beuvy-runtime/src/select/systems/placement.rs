//! Backward-compatible alias for the shared popup placement.
//!
//! Select panel placement is now [`crate::popup::sync_popup_panel_placement`].
//! This module only re-exports that contract so existing imports keep
//! compiling; it contains no independent placement algorithm.

pub(crate) use crate::popup::sync_popup_panel_placement as sync_select_panel_placement;

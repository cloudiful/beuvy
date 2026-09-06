//! Low-level popup placement contract.
//!
//! [`PopupPanel`] binds a panel to an anchor; [`sync_popup_panel_placement`]
//! positions visible [`Node`]s (flip, clamp, anchor width, max height,
//! scroll). Open state, display, focus, and keyboard stay with the owner.

use bevy::prelude::*;
use bevy::ui::Val::{Auto, Px};
use bevy::window::PrimaryWindow;

/// Gap between anchor and panel in logical pixels.
pub const DEFAULT_POPUP_GAP: f32 = 6.0;
/// Minimum height used when choosing above/below placement.
pub const DEFAULT_POPUP_MIN_HEIGHT: f32 = 48.0;
/// Upper bound for the computed `max-height`.
pub const DEFAULT_POPUP_MAX_HEIGHT: f32 = 360.0;

/// Floating panel bound to an anchor entity.
///
/// Fields stay private so invalid bounds are sanitized. Use builders/accessors.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct PopupPanel {
    anchor: Entity,
    gap: f32,
    min_height: f32,
    max_height: f32,
    match_anchor_width: bool,
}

fn sanitize_gap(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        DEFAULT_POPUP_GAP
    }
}

fn sanitize_height(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        fallback
    }
}

fn normalize_bounds(min_height: f32, max_height: f32) -> (f32, f32) {
    if min_height <= max_height {
        (min_height, max_height)
    } else {
        (max_height, min_height)
    }
}

fn set_if_diff<T: PartialEq>(slot: &mut T, value: T) {
    if *slot != value {
        *slot = value;
    }
}

impl PopupPanel {
    /// Creates a panel bound to `anchor` with default bounds.
    pub fn new(anchor: Entity) -> Self {
        Self {
            anchor,
            gap: DEFAULT_POPUP_GAP,
            min_height: DEFAULT_POPUP_MIN_HEIGHT,
            max_height: DEFAULT_POPUP_MAX_HEIGHT,
            match_anchor_width: true,
        }
    }

    /// Anchor the panel is positioned against.
    pub fn anchor(&self) -> Entity {
        self.anchor
    }

    /// Rebinds the anchor. Missing anchors are skipped by the system.
    pub fn set_anchor(&mut self, anchor: Entity) {
        self.anchor = anchor;
    }

    /// Builder variant of [`PopupPanel::set_anchor`].
    pub fn with_anchor(mut self, anchor: Entity) -> Self {
        self.anchor = anchor;
        self
    }

    /// Gap in logical pixels, always `>= 0`.
    pub fn gap(&self) -> f32 {
        self.gap
    }

    /// Sets gap; sanitized, never panics.
    pub fn set_gap(&mut self, gap: f32) {
        self.gap = sanitize_gap(gap);
    }

    /// Builder variant of [`PopupPanel::set_gap`].
    pub fn with_gap(mut self, gap: f32) -> Self {
        self.set_gap(gap);
        self
    }

    /// Minimum height for flip decisions, always `>= 0`.
    pub fn min_height(&self) -> f32 {
        self.min_height
    }

    /// Sets minimum height; sanitized and ordered against `max_height`.
    pub fn set_min_height(&mut self, min_height: f32) {
        let sanitized = sanitize_height(min_height, DEFAULT_POPUP_MIN_HEIGHT);
        let (min, max) = normalize_bounds(sanitized, self.max_height);
        self.min_height = min;
        self.max_height = max;
    }

    /// Builder variant of [`PopupPanel::set_min_height`].
    pub fn with_min_height(mut self, min_height: f32) -> Self {
        self.set_min_height(min_height);
        self
    }

    /// Maximum height cap, always `>= min_height`.
    pub fn max_height(&self) -> f32 {
        self.max_height
    }

    /// Sets maximum height; sanitized and ordered against `min_height`.
    pub fn set_max_height(&mut self, max_height: f32) {
        let sanitized = sanitize_height(max_height, DEFAULT_POPUP_MAX_HEIGHT);
        let (min, max) = normalize_bounds(self.min_height, sanitized);
        self.min_height = min;
        self.max_height = max;
    }

    /// Builder variant of [`PopupPanel::set_max_height`].
    pub fn with_max_height(mut self, max_height: f32) -> Self {
        self.set_max_height(max_height);
        self
    }

    /// Whether placement forces `min-width` to the anchor width.
    pub fn match_anchor_width(&self) -> bool {
        self.match_anchor_width
    }

    /// Builder to opt out of anchor-width matching (date picker compact).
    pub fn with_match_anchor_width(mut self, value: bool) -> Self {
        self.match_anchor_width = value;
        self
    }
}

/// Registers [`sync_popup_panel_placement`] once per [`App`].
pub struct PopupPlugin;

impl Plugin for PopupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_popup_panel_placement);
    }
}

/// Positions visible popups against their anchors.
///
/// Skips hidden panels without side effects, skips missing anchors without
/// panicking, and only writes [`Node`] fields when values differ.
pub fn sync_popup_panel_placement(
    popups: Query<(Entity, &PopupPanel, &mut Node, &ComputedNode)>,
    anchors: Query<(&ComputedNode, &UiGlobalTransform)>,
    parents: Query<&ChildOf>,
    ancestors: Query<(&Node, &ComputedNode, &UiGlobalTransform), Without<PopupPanel>>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
) {
    let window_rect = primary_window.iter().next().map(|window| Rect {
        min: Vec2::ZERO,
        max: window.size(),
    });
    for (entity, popup, mut panel_node, panel_computed) in popups {
        if panel_node.display == Display::None {
            continue;
        }
        let Ok((anchor_computed, anchor_transform)) = anchors.get(popup.anchor) else {
            continue;
        };
        let gap = sanitize_gap(popup.gap);
        let (min_height, max_height) = normalize_bounds(
            sanitize_height(popup.min_height, DEFAULT_POPUP_MIN_HEIGHT),
            sanitize_height(popup.max_height, DEFAULT_POPUP_MAX_HEIGHT),
        );
        let trigger_rect = node_global_rect(anchor_computed, anchor_transform);
        let clip_rect = nearest_vertical_clip_rect(entity, &parents, &ancestors)
            .or(window_rect)
            .unwrap_or(trigger_rect);
        let below_space = (clip_rect.max.y - trigger_rect.max.y - gap).max(0.0);
        let above_space = (trigger_rect.min.y - clip_rect.min.y - gap).max(0.0);
        let open_up = below_space < min_height && above_space > below_space;
        let available_space = if open_up { above_space } else { below_space };
        let max_height = available_space.max(min_height).min(max_height);
        let panel_height = panel_computed.size().y * panel_computed.inverse_scale_factor();
        let panel_width = panel_computed.size().x * panel_computed.inverse_scale_factor();
        let trigger_width = anchor_computed.size().x * anchor_computed.inverse_scale_factor();
        let left = trigger_rect.min.x - clip_rect.min.x;
        let top = if open_up {
            trigger_rect.min.y - clip_rect.min.y - panel_height - gap
        } else {
            trigger_rect.max.y - clip_rect.min.y + gap
        };
        let clamped_left = left.clamp(0.0, (clip_rect.width() - panel_width).max(0.0));
        let clamped_top = top.clamp(0.0, (clip_rect.height() - panel_height).max(0.0));
        // Absolute offsets are parent-relative, while trigger/clip math is
        // global; convert so nested pickers do not double-apply the offset.
        let parent_rect = parents
            .get(entity)
            .ok()
            .and_then(|child| ancestors.get(child.parent()).ok())
            .map(|(_, computed, transform)| node_global_rect(computed, transform));
        let (left_parent, top_parent) = match parent_rect {
            Some(parent) => (
                clip_rect.min.x + clamped_left - parent.min.x,
                clip_rect.min.y + clamped_top - parent.min.y,
            ),
            None => (clamped_left, clamped_top),
        };
        set_if_diff(&mut panel_node.left, Px(left_parent));
        set_if_diff(&mut panel_node.right, Auto);
        set_if_diff(&mut panel_node.top, Px(top_parent));
        set_if_diff(&mut panel_node.bottom, Auto);
        if popup.match_anchor_width {
            set_if_diff(&mut panel_node.min_width, Px(trigger_width));
        }
        set_if_diff(&mut panel_node.margin.top, Px(0.0));
        set_if_diff(&mut panel_node.margin.bottom, Px(0.0));
        set_if_diff(&mut panel_node.max_height, Px(max_height));
        set_if_diff(&mut panel_node.overflow, Overflow::scroll_y());
    }
}

fn nearest_vertical_clip_rect(
    mut entity: Entity,
    parents: &Query<&ChildOf>,
    ancestors: &Query<(&Node, &ComputedNode, &UiGlobalTransform), Without<PopupPanel>>,
) -> Option<Rect> {
    while let Ok(parent) = parents.get(entity) {
        entity = parent.parent();
        let Ok((node, computed, transform)) = ancestors.get(entity) else {
            continue;
        };
        if !node.overflow.y.is_visible() {
            return Some(node_global_rect(computed, transform));
        }
    }
    None
}

fn node_global_rect(computed: &ComputedNode, transform: &UiGlobalTransform) -> Rect {
    let (_, _, center) = transform.to_scale_angle_translation();
    let physical = Rect::from_center_size(center, computed.size());
    let inverse = computed.inverse_scale_factor();
    Rect {
        min: physical.min * inverse,
        max: physical.max * inverse,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn computed_node(width: f32, height: f32) -> ComputedNode {
        ComputedNode {
            size: Vec2::new(width, height),
            inverse_scale_factor: 1.0,
            ..default()
        }
    }
    fn spawn_popup(app: &mut App, trigger_y: f32, popup: Option<PopupPanel>) -> (Entity, Entity) {
        let root = app
            .world_mut()
            .spawn((
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                computed_node(300.0, 300.0),
                UiGlobalTransform::default(),
            ))
            .id();
        let anchor = app
            .world_mut()
            .spawn((
                computed_node(160.0, 32.0),
                UiGlobalTransform::from_translation(Vec2::new(0.0, trigger_y)),
            ))
            .id();
        let panel = app
            .world_mut()
            .spawn((
                popup.unwrap_or_else(|| PopupPanel::new(anchor)),
                Node {
                    display: Display::Flex,
                    max_height: Px(360.0),
                    ..default()
                },
                computed_node(160.0, 120.0),
            ))
            .id();
        app.world_mut().entity_mut(root).add_child(anchor);
        app.world_mut().entity_mut(root).add_child(panel);
        (anchor, panel)
    }
    #[test]
    fn popup_defaults_match_contract() {
        let panel = PopupPanel::new(Entity::PLACEHOLDER);
        assert_eq!(panel.gap(), DEFAULT_POPUP_GAP);
        assert_eq!(panel.min_height(), DEFAULT_POPUP_MIN_HEIGHT);
        assert_eq!(panel.max_height(), DEFAULT_POPUP_MAX_HEIGHT);
        assert_eq!(panel.anchor(), Entity::PLACEHOLDER);
    }
    #[test]
    fn popup_invalid_bounds_are_sanitized_without_panic() {
        let panel = PopupPanel::new(Entity::PLACEHOLDER)
            .with_gap(-5.0)
            .with_min_height(-10.0)
            .with_max_height(-20.0);
        assert_eq!(panel.gap(), 0.0);
        assert_eq!(panel.min_height(), 0.0);
        assert_eq!(panel.max_height(), 0.0);
        let reversed = PopupPanel::new(Entity::PLACEHOLDER)
            .with_min_height(300.0)
            .with_max_height(100.0);
        assert!(reversed.min_height() <= reversed.max_height());
        let non_finite = PopupPanel::new(Entity::PLACEHOLDER)
            .with_gap(f32::NAN)
            .with_min_height(f32::INFINITY)
            .with_max_height(f32::NAN);
        assert!(non_finite.gap().is_finite());
        assert!(non_finite.min_height().is_finite());
        assert!(non_finite.max_height().is_finite());
    }
    #[test]
    fn popup_skips_hidden_panels_without_side_effects() {
        let mut app = App::new();
        app.add_systems(Update, sync_popup_panel_placement);
        let (_anchor, panel) = spawn_popup(&mut app, 0.0, None);
        app.world_mut()
            .get_mut::<Node>(panel)
            .expect("panel node")
            .display = Display::None;
        let before = app.world().get::<Node>(panel).expect("panel node").clone();
        app.update();
        assert_eq!(&before, app.world().get::<Node>(panel).expect("panel node"));
    }
    #[test]
    fn popup_skips_invalid_anchor_without_panic() {
        let mut app = App::new();
        app.add_systems(Update, sync_popup_panel_placement);
        let (_anchor, panel) =
            spawn_popup(&mut app, 0.0, Some(PopupPanel::new(Entity::PLACEHOLDER)));
        let before = app.world().get::<Node>(panel).expect("panel node").clone();
        app.update();
        assert_eq!(&before, app.world().get::<Node>(panel).expect("panel node"));
    }
    #[test]
    fn popup_nested_parent_uses_parent_relative_offsets() {
        let mut app = App::new();
        app.add_systems(Update, sync_popup_panel_placement);
        let outer = app.world_mut().spawn((Node { overflow: Overflow::scroll_y(), ..default() }, computed_node(400.0, 400.0), UiGlobalTransform::from_translation(Vec2::new(200.0, 200.0)))).id();
        let mid = app.world_mut().spawn((Node::default(), computed_node(200.0, 42.0), UiGlobalTransform::from_translation(Vec2::new(150.0, 121.0)))).id();
        let anchor = app.world_mut().spawn((computed_node(160.0, 32.0), UiGlobalTransform::from_translation(Vec2::new(130.0, 116.0)))).id();
        let panel = app.world_mut().spawn((PopupPanel::new(anchor), Node { display: Display::Flex, ..default() }, computed_node(160.0, 120.0))).id();
        app.world_mut().entity_mut(outer).add_child(mid);
        app.world_mut().entity_mut(mid).add_children(&[anchor, panel]);
        app.update();
        let node = app.world().get::<Node>(panel).expect("panel");
        // Trigger at (50,100), clip at (0,0): clip-relative (50,138) must map to parent-relative (0,38).
        assert_eq!(node.left, Px(0.0));
        assert_eq!(node.top, Px(38.0));
    }
    #[test]
    fn popup_custom_max_height_caps_placement() {
        let mut app = App::new();
        app.add_systems(Update, sync_popup_panel_placement);
        let (_anchor, panel) = spawn_popup(&mut app, 0.0, None);
        app.world_mut()
            .get_mut::<PopupPanel>(panel)
            .expect("popup")
            .set_max_height(100.0);
        app.world_mut()
            .entity_mut(panel)
            .insert(ScrollPosition(Vec2::new(0.0, 24.0)));
        app.update();
        let node = app.world().get::<Node>(panel).expect("panel node");
        assert_eq!(node.max_height, Px(100.0));
        assert_eq!(node.min_width, Px(160.0));
        assert_eq!(node.overflow, Overflow::scroll_y());
        assert_eq!(
            app.world().get::<ScrollPosition>(panel).expect("scroll").0,
            Vec2::new(0.0, 24.0)
        );
    }
}

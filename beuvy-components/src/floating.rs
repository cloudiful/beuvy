use beuvy_runtime::{
    focus::{UiFocusable, hidden_outline},
    navigation::{FocusScope, NavigationActivate, NavigationPlugin},
    overlay::{DismissiblePopup, Overlay, OverlayStack},
    popup::{PopupPanel, PopupPlugin, sync_popup_panel_placement},
    theme::{ComponentStyle, ComponentTheme},
};
use bevy::{input_focus::InputFocus, picking::hover::Hovered, prelude::*, window::PrimaryWindow};

#[derive(Component, Default, Clone, Debug)]
#[require(Overlay, FocusScope, ComponentStyle)]
pub struct Dialog {
    pub open: bool,
}

#[derive(Component, Default, Clone, Debug)]
#[require(Node, Hovered)]
pub struct Tooltip {
    pub text: String,
}

#[derive(Component, Default, Clone, Copy, Debug)]
#[require(Node, UiFocusable = UiFocusable, Outline = hidden_outline())]
pub struct Popover;

#[derive(Component, Default, Clone, Copy, Debug)]
#[require(Node, UiFocusable = UiFocusable, Outline = hidden_outline())]
pub struct ContextMenu;

#[derive(Component, Default, Clone, Copy, Debug)]
#[require(Node)]
pub struct FloatingContent;

#[derive(Component, Clone, Debug)]
#[require(Node, ComponentStyle)]
pub struct Toast {
    pub text: String,
    pub timeout: f32,
}

impl Default for Toast {
    fn default() -> Self {
        Self {
            text: String::new(),
            timeout: 3.0,
        }
    }
}

#[derive(Message, Clone, Copy, Debug)]
pub struct ToastTimeout {
    pub entity: Entity,
}

#[derive(Component, Default)]
struct Elapsed(f32);

#[derive(Component)]
struct LabelText;

#[derive(Component, Default)]
struct PanelState {
    open: bool,
    cursor: Option<Vec2>,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FloatingSet;

pub struct FloatingPlugin;

impl Plugin for FloatingPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<NavigationPlugin>() {
            app.add_plugins(NavigationPlugin);
        }
        if !app.is_plugin_added::<PopupPlugin>() {
            app.add_plugins(PopupPlugin);
        }
        app.init_resource::<ComponentTheme>()
            .add_message::<ToastTimeout>()
            .add_systems(
                Update,
                (sync_surfaces, prepare_panels, interact, tick_toasts)
                    .chain()
                    .in_set(FloatingSet)
                    .before(sync_popup_panel_placement),
            )
            .add_systems(Update, position_menus.after(sync_popup_panel_placement))
            .add_systems(
                PostUpdate,
                crate::controls::label_colors::<Or<(With<Dialog>, With<Toast>)>>
                    .before(beuvy_runtime::transition::TransitionSet),
            );
    }
}

fn surface(node: &mut Node) {
    node.position_type = PositionType::Absolute;
    node.flex_direction = FlexDirection::Column;
    node.border = UiRect::all(px(1));
    node.padding = UiRect::axes(px(14), px(10));
    node.border_radius = BorderRadius::all(px(10));
}

fn styled_surface(
    node: &mut Node,
    style: &ComponentStyle,
    theme: &ComponentTheme,
) -> (BackgroundColor, BorderColor) {
    surface(node);
    node.width = style.width.unwrap_or(Val::Auto);
    node.height = style.height.unwrap_or(Val::Auto);
    node.border = style.border.unwrap_or(node.border);
    node.padding = style.padding.unwrap_or(node.padding);
    node.border_radius = style.radius.unwrap_or(node.border_radius);
    (
        BackgroundColor(style.background.unwrap_or(theme.surface)),
        BorderColor::all(style.border_color.unwrap_or(theme.border)),
    )
}

#[allow(clippy::too_many_arguments)]
fn sync_surfaces(
    mut commands: Commands,
    theme: Res<ComponentTheme>,
    fonts: Option<Res<beuvy_runtime::text::FontResource>>,
    mut dialogs: Query<(
        Entity,
        Ref<Dialog>,
        Ref<ComponentStyle>,
        &mut Overlay,
        &mut FocusScope,
        &mut Node,
    )>,
    mut toasts: Query<(Entity, Ref<Toast>, Ref<ComponentStyle>, &mut Node), Without<Dialog>>,
    labels: Query<(), With<LabelText>>,
    mut removed: RemovedComponents<Dialog>,
    mut removed_toasts: RemovedComponents<Toast>,
    children: Query<&Children>,
) {
    for id in removed.read() {
        if !dialogs.contains(id)
            && let Ok(mut e) = commands.get_entity(id)
        {
            e.remove::<(Overlay, FocusScope, BackgroundColor, BorderColor)>();
        }
    }
    for id in removed_toasts.read() {
        if !toasts.contains(id)
            && let Ok(mut e) = commands.get_entity(id)
        {
            e.remove::<(Elapsed, GlobalZIndex, BackgroundColor, BorderColor)>();
            if let Ok(kids) = children.get(id) {
                for child in kids.iter().filter(|&c| labels.contains(c)) {
                    commands.entity(child).try_despawn();
                }
            }
        }
    }
    for (id, dialog, style, mut overlay, mut scope, mut node) in &mut dialogs {
        if dialog.is_changed() {
            overlay.open = dialog.open;
            scope.autofocus = true;
        }
        if dialog.is_changed() || theme.is_changed() || style.is_changed() {
            commands
                .entity(id)
                .insert(styled_surface(&mut node, &style, &theme));
            node.padding = style.padding.unwrap_or(UiRect::all(px(20)));
            node.border_radius = style.radius.unwrap_or(BorderRadius::all(px(14)));
            node.align_self = AlignSelf::Center;
            node.justify_self = JustifySelf::Center;
        }
    }
    for (id, toast, style, mut node) in &mut toasts {
        if !toast.is_changed() && !theme.is_changed() && !style.is_changed() {
            continue;
        }
        commands
            .entity(id)
            .insert(styled_surface(&mut node, &style, &theme));
        if !toast.is_changed() {
            continue;
        }
        commands
            .entity(id)
            .insert((Elapsed::default(), GlobalZIndex(10000)));
        node.display = Display::Flex;
        node.right = px(16);
        for child in children
            .get(id)
            .into_iter()
            .flat_map(|k| k.iter())
            .filter(|&c| labels.contains(c))
        {
            commands.entity(child).try_despawn();
        }
        if !toast.text.is_empty() {
            commands.spawn((
                LabelText,
                Text::new(&toast.text),
                beuvy_runtime::theme::component_font(fonts.as_deref(), 15.),
                TextColor(style.foreground.unwrap_or(theme.text)),
                ComponentStyle::default(),
                ChildOf(id),
            ));
        }
    }
}

fn tick_toasts(
    time: Option<Res<Time>>,
    mut toasts: Query<(Entity, &Toast, &mut Elapsed, &mut Node, &ComputedNode)>,
    mut events: MessageWriter<ToastTimeout>,
) {
    let mut bottom = 16.;
    for (id, toast, mut elapsed, mut node, size) in &mut toasts {
        if elapsed.0 < 0. || node.display == Display::None {
            continue;
        }
        elapsed.0 += time.as_ref().map_or(0., |t| t.delta_secs());
        if toast.timeout > 0. && elapsed.0 >= toast.timeout {
            elapsed.0 = -1.;
            node.display = Display::None;
            events.write(ToastTimeout { entity: id });
        } else {
            if node.bottom != px(bottom) {
                node.bottom = px(bottom);
            }
            bottom += size.size().y * size.inverse_scale_factor() + 8.;
        }
    }
}

type Trigger = Or<(With<Tooltip>, With<Popover>, With<ContextMenu>)>;

fn prepare_panels(
    mut commands: Commands,
    theme: Res<ComponentTheme>,
    fonts: Option<Res<beuvy_runtime::text::FontResource>>,
    triggers: Query<Has<Tooltip>, Trigger>,
    tips: Query<(Entity, Ref<Tooltip>, Option<&Children>)>,
    content: Query<(), With<FloatingContent>>,
    generated: Query<(), With<LabelText>>,
    labels: Query<&Children, With<LabelText>>,
    mut panels: Query<(Entity, &ChildOf, &mut Node, Option<&PanelState>), With<FloatingContent>>,
) {
    for (id, tip, kids) in &tips {
        let mut named = false;
        let mut label = None;
        for child in kids.into_iter().flat_map(|k| k.iter()) {
            if generated.contains(child) {
                label = Some(child);
            } else if content.contains(child) {
                named = true;
            }
        }
        if named || tip.text.is_empty() {
            if let Some(label) = label {
                commands.entity(label).try_despawn();
            }
        } else if let Some(label) = label {
            if (tip.is_changed() || theme.is_changed())
                && let Ok(children) = labels.get(label)
            {
                for child in children.iter() {
                    commands
                        .entity(child)
                        .insert((Text::new(&tip.text), TextColor(theme.surface)));
                }
            }
        } else {
            let mut node = Node::default();
            surface(&mut node);
            node.width = px(210);
            node.max_width = Val::Vw(90.);
            node.display = Display::None;
            commands
                .spawn((
                    node,
                    LabelText,
                    FloatingContent,
                    ChildOf(id),
                    PanelState::default(),
                    PopupPanel::new(id).with_match_anchor_width(false),
                    GlobalZIndex(900),
                    Pickable::IGNORE,
                    BackgroundColor(theme.text),
                    BorderColor::all(theme.text),
                ))
                .with_child((
                    Text::new(&tip.text),
                    beuvy_runtime::theme::component_font(fonts.as_deref(), 14.),
                    TextColor(theme.surface),
                    Pickable::IGNORE,
                ));
        }
    }
    for (id, parent, mut node, state) in &mut panels {
        let anchor = parent.parent();
        let Ok(tip) = triggers.get(anchor) else {
            if generated.contains(id) {
                commands.entity(id).try_despawn();
            } else if state.is_some() {
                node.display = Display::None;
                commands.entity(id).remove::<(
                    PanelState,
                    PopupPanel,
                    GlobalZIndex,
                    DismissiblePopup,
                    Pickable,
                    BackgroundColor,
                    BorderColor,
                )>();
            }
            continue;
        };
        if state.is_none() {
            surface(&mut node);
            if node.width == Val::Auto {
                node.width = px(210);
                node.max_width = Val::Vw(90.);
            }
            node.display = Display::None;
            commands.entity(id).insert((
                PanelState::default(),
                PopupPanel::new(anchor).with_match_anchor_width(false),
                GlobalZIndex(900),
            ));
            if tip {
                commands.entity(id).insert(Pickable::IGNORE);
            } else {
                commands
                    .entity(id)
                    .insert((DismissiblePopup, Pickable::default()));
            }
        }
        if state.is_none() || theme.is_changed() {
            commands
                .entity(id)
                .insert(if tip && generated.contains(id) {
                    (BackgroundColor(theme.text), BorderColor::all(theme.text))
                } else {
                    (
                        BackgroundColor(theme.surface),
                        BorderColor::all(theme.border),
                    )
                });
        }
    }
}

fn interact(
    mut clicks: MessageReader<PointerClick>,
    mut activated: MessageReader<NavigationActivate>,
    mut focus: ResMut<InputFocus>,
    stack: Res<OverlayStack>,
    parents: Query<&ChildOf>,
    tips: Query<&Hovered, With<Tooltip>>,
    menus: Query<(), With<ContextMenu>>,
    mut panels: Query<(
        Entity,
        &PopupPanel,
        &mut PanelState,
        &mut Node,
        &mut GlobalZIndex,
    )>,
) {
    let click = clicks.read().last();
    let activated = activated.read().last().map(|event| event.0);
    let inside = |target, root| target == root || parents.iter_ancestors(target).any(|p| p == root);
    for (id, panel, mut state, mut node, mut z) in &mut panels {
        let anchor = panel.anchor();
        let trigger = |e| inside(e, anchor) && !inside(e, id);
        if stack.top().is_some_and(|top| !inside(anchor, top)) {
            state.open = false;
        } else if let Ok(hover) = tips.get(anchor) {
            let layer = stack.tooltip_layer();
            if z.0 != layer {
                z.0 = layer;
            }
            state.open = focus.get().is_some_and(trigger) || hover.0;
        } else if stack.popup_cancel_target() == Some(id) {
            state.open = false;
            if focus.get().is_some_and(|e| inside(e, id)) {
                focus.set(anchor, bevy::input_focus::FocusCause::Navigated);
            }
        } else if let Some(target) = activated {
            if trigger(target) {
                state.open = !state.open;
                state.cursor = None;
            } else if stack.allows_popup_dismiss(id)
                && (!inside(target, id) || menus.contains(anchor))
            {
                state.open = false;
            }
        } else if let Some(click) = click {
            let menu = menus.contains(anchor);
            if trigger(click.entity)
                && click.button
                    == if menu {
                        PointerButton::Secondary
                    } else {
                        PointerButton::Primary
                    }
            {
                state.open = menu || !state.open;
                state.cursor = menu.then_some(click.pointer.position);
            } else if stack.allows_popup_dismiss(id) && (!inside(click.entity, id) || menu) {
                state.open = false;
            }
        }
        let display = if state.open {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

fn position_menus(
    mut panels: Query<(&PopupPanel, &PanelState, &ComputedNode, &mut Node)>,
    anchors: Query<(&ComputedNode, &UiGlobalTransform)>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    for (panel, state, computed, mut node) in &mut panels {
        let Some(mut point) = state.cursor.filter(|_| state.open) else {
            continue;
        };
        let Ok((size, transform)) = anchors.get(panel.anchor()) else {
            continue;
        };
        let origin = (transform.to_scale_angle_translation().2 - size.size() * 0.5)
            * size.inverse_scale_factor();
        if let Some(window) = windows.iter().next() {
            let bounds = window.size() - computed.size() * computed.inverse_scale_factor();
            point = point.clamp(Vec2::ZERO, bounds.max(Vec2::ZERO));
        }
        node.left = px(point.x - origin.x);
        node.top = px(point.y - origin.y);
    }
}

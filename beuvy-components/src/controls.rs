use beuvy_runtime::{
    button::{Button, ButtonClickMessage, DisabledButton},
    focus::{UiFocusable, hidden_outline},
    interaction_style::UiDisabled,
    navigation::NavigationPlugin,
    theme::{ComponentSize, ComponentTheme},
};
use bevy::{input_focus::InputFocus, prelude::*, ui::UiSystems};

#[derive(Component, Clone, Debug, Default)]
#[require(Node, BackgroundColor, Button, UiFocusable = UiFocusable, Outline = hidden_outline())]
pub struct Switch {
    pub checked: bool,
    pub disabled: bool,
    pub variant: String,
    pub size: ComponentSize,
}

#[derive(Component, Clone, Debug, Default)]
#[require(Node, BackgroundColor)]
pub struct Badge {
    pub variant: String,
    pub size: ComponentSize,
}

#[derive(Component, Clone, Debug, Default)]
#[require(Node)]
pub struct Tabs {
    pub size: ComponentSize,
}

#[derive(Component, Clone, Debug, Default)]
#[require(Node, BackgroundColor, Button, UiFocusable = UiFocusable, Outline = hidden_outline())]
pub struct Tab {
    pub active: bool,
    pub disabled: bool,
    pub variant: String,
    pub size: ComponentSize,
}

#[derive(Component)]
struct Thumb;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ControlClicks;

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<NavigationPlugin>() {
            app.add_plugins(NavigationPlugin);
        }
        app.init_resource::<ComponentTheme>()
            .add_systems(Update, pointer_clicks.in_set(ControlClicks))
            .add_systems(
                PostUpdate,
                (switches, labels, tabs, label_colors)
                    .before(beuvy_runtime::transition::TransitionSet)
                    .before(beuvy_runtime::overlay::OverlaySet::Stack),
            )
            .add_systems(
                PostUpdate,
                focus_outline
                    .after(beuvy_runtime::overlay::OverlaySet::Stack)
                    .before(UiSystems::Layout),
            );
    }
}

fn label_colors(
    theme: Res<ComponentTheme>,
    controls: Query<
        (&Children, Option<Ref<Tab>>, Option<Ref<Badge>>),
        Or<(With<Tab>, With<Badge>)>,
    >,
    mut labels: Query<&mut TextColor, With<Text>>,
) {
    for (children, tab, badge) in &controls {
        let changed = theme.is_changed()
            || tab.as_ref().is_some_and(|t| t.is_changed())
            || badge.as_ref().is_some_and(|b| b.is_changed());
        let color = match tab.as_deref() {
            Some(t) if t.disabled => theme.muted,
            Some(t) if !t.active => theme.text,
            _ => theme.on_accent,
        };
        for child in children.iter() {
            if let Ok(mut label) = labels.get_mut(child)
                && (changed || label.is_added())
            {
                label.set_if_neq(TextColor(color));
            }
        }
    }
}

fn focus_outline(
    theme: Res<ComponentTheme>,
    focus: Res<InputFocus>,
    mut outlines: Query<(Entity, &mut Outline), Or<(With<Switch>, With<Tab>)>>,
) {
    for (entity, mut outline) in &mut outlines {
        let color = if focus.get() == Some(entity) {
            theme.accent
        } else {
            Color::NONE
        };
        if outline.color != color {
            outline.color = color;
        }
    }
}

fn pointer_clicks(
    mut pointers: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    buttons: Query<&Button>,
    controls: Query<
        (),
        (
            Or<(With<Switch>, With<Tab>)>,
            Without<DisabledButton>,
            Without<UiDisabled>,
        ),
    >,
    mut clicks: MessageWriter<ButtonClickMessage>,
) {
    for click in pointers
        .read()
        .filter(|c| c.button == PointerButton::Primary)
    {
        if let Some((entity, button)) = std::iter::once(click.entity)
            .chain(parents.iter_ancestors(click.entity))
            .find_map(|id| buttons.get(id).ok().map(|button| (id, button)))
            && controls.contains(entity)
        {
            clicks.write(ButtonClickMessage {
                entity,
                button: button.clone(),
            });
        }
    }
}

fn disabled(commands: &mut Commands, entity: Entity, disabled: bool) {
    if disabled {
        commands.entity(entity).insert((DisabledButton, UiDisabled));
    } else {
        commands
            .entity(entity)
            .remove::<(DisabledButton, UiDisabled)>();
    }
}

fn switches(
    mut commands: Commands,
    theme: Res<ComponentTheme>,
    mut switches: Query<(
        Entity,
        Ref<Switch>,
        &mut Node,
        &mut BackgroundColor,
        Option<&Children>,
    )>,
    thumbs: Query<(), With<Thumb>>,
) {
    for (entity, switch, mut node, mut color, children) in &mut switches {
        if !switch.is_changed() && !theme.is_changed() {
            continue;
        }
        if switch.is_changed() {
            disabled(&mut commands, entity, switch.disabled);
        }
        let height = switch.size.height();
        node.width = px(height * 1.8);
        node.height = px(height);
        node.flex_shrink = 0.;
        node.padding = UiRect::all(px(3));
        node.border_radius = BorderRadius::MAX;
        node.align_items = AlignItems::Center;
        node.justify_content = if switch.checked {
            JustifyContent::End
        } else {
            JustifyContent::Start
        };
        color.0 = if switch.checked {
            theme.color(&switch.variant)
        } else {
            theme.track
        };
        let thumb = (
            Node {
                width: px(height - 6.),
                height: px(height - 6.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(if switch.disabled {
                theme.muted
            } else {
                theme.on_accent
            }),
        );
        if let Some(id) = children.and_then(|c| c.iter().find(|id| thumbs.contains(*id))) {
            commands.entity(id).insert(thumb);
        } else {
            commands
                .entity(entity)
                .with_child((Thumb, Pickable::IGNORE, thumb));
        }
    }
}

fn labels(
    mut commands: Commands,
    theme: Res<ComponentTheme>,
    mut labels: Query<
        (
            Entity,
            Option<Ref<Tab>>,
            Option<Ref<Badge>>,
            &mut Node,
            &mut BackgroundColor,
        ),
        Or<(With<Tab>, With<Badge>)>,
    >,
) {
    for (entity, tab, badge, mut node, mut color) in &mut labels {
        let size = if let Some(tab) = tab {
            if !tab.is_changed() && !theme.is_changed() {
                continue;
            }
            if tab.is_changed() {
                disabled(&mut commands, entity, tab.disabled);
            }
            color.0 = if tab.disabled {
                theme.track
            } else if tab.active {
                theme.color(&tab.variant)
            } else {
                theme.surface
            };
            node.border_radius = BorderRadius::all(px(tab.size.padding()));
            tab.size
        } else if let Some(badge) = badge {
            if !badge.is_changed() && !theme.is_changed() {
                continue;
            }
            color.0 = theme.color(&badge.variant);
            node.border_radius = BorderRadius::MAX;
            badge.size
        } else {
            continue;
        };
        node.min_height = px(size.height());
        node.padding = UiRect::horizontal(px(size.padding()));
        node.align_items = AlignItems::Center;
        node.justify_content = JustifyContent::Center;
    }
}

fn tabs(mut tabs: Query<(&Tabs, &mut Node), Changed<Tabs>>) {
    for (tabs, mut node) in &mut tabs {
        node.column_gap = px(tabs.size.padding());
        node.row_gap = node.column_gap;
    }
}

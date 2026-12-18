use crate::button::{ButtonClickMessage, DisabledButton};
use crate::overlay::OverlayStack;
use crate::select::model::{
    Select, SelectOptionButton, SelectPanel, SelectTrigger, SelectValueChangedMessage,
};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;

pub(crate) fn close_selects_on_foreign_click(
    stack: Option<Res<OverlayStack>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut pointer_clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    mut selects: Query<&mut Select>,
    mut panels: Query<&mut Node, With<SelectPanel>>,
) {
    let click = pointer_clicks.read().last().map(|click| click.entity);
    let cancel = stack.as_deref().and_then(OverlayStack::popup_cancel_target);
    if click.is_none() && cancel.is_none() {
        return;
    }
    for mut select in &mut selects {
        if !select.open
            || stack
                .as_deref()
                .is_some_and(|s| !s.allows_popup_dismiss(select.panel))
        {
            continue;
        }
        if cancel == Some(select.panel) {
            if let Some(focus) = focus.as_deref_mut() {
                focus.set(select.trigger, FocusCause::Navigated);
            }
        } else if click.is_none_or(|id| {
            std::iter::once(id)
                .chain(parents.iter_ancestors(id))
                .any(|e| e == select.trigger || e == select.panel)
        }) {
            continue;
        }
        set_open(&mut select, &mut panels, false);
    }
}

pub(crate) fn handle_select_clicks(
    mut clicks: MessageReader<ButtonClickMessage>,
    triggers: Query<&SelectTrigger, Without<DisabledButton>>,
    options: Query<&SelectOptionButton, Without<DisabledButton>>,
    mut selects: Query<&mut Select>,
    mut panels: Query<&mut Node, With<SelectPanel>>,
    mut changes: MessageWriter<SelectValueChangedMessage>,
    mut focus: Option<ResMut<InputFocus>>,
) {
    for event in clicks.read() {
        if let Ok(trigger) = triggers.get(event.entity) {
            let opening = selects
                .get(trigger.select)
                .is_ok_and(|s| !s.open && !s.disabled);
            for mut select in &mut selects {
                let open = opening && select.trigger == event.entity;
                if select.open != open {
                    set_open(&mut select, &mut panels, open);
                }
            }
        } else if let Ok(option) = options.get(event.entity) {
            let Ok(mut select) = selects.get_mut(option.select) else {
                continue;
            };
            if !select.open || select.disabled {
                continue;
            }
            if select.value != option.value {
                select.value = option.value.clone();
                changes.write(SelectValueChangedMessage {
                    entity: option.select,
                    name: select.name.clone(),
                    value: select.value.clone(),
                });
            }
            if let Some(focus) = focus.as_deref_mut()
                && focus.get() == Some(event.entity)
            {
                focus.set(select.trigger, FocusCause::Navigated);
            }
            set_open(&mut select, &mut panels, false);
        }
    }
}

fn set_open(select: &mut Select, panels: &mut Query<&mut Node, With<SelectPanel>>, open: bool) {
    select.open = open;
    if let Ok(mut panel) = panels.get_mut(select.panel) {
        panel.display = if open { Display::Flex } else { Display::None };
    }
}

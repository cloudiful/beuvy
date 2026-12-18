use super::{
    DeclarativeUiBuildContext, DeclarativeUiRuntimeValues, keyed::source,
    spawn::spawn_declarative_ui_tree_inner,
};
use crate::{
    DeclarativeUiAsset, DeclarativeUiNode, NativeComponentSpec, NativeProp, NativePropKind,
    NativeProps, NativeUiComponent, UiValue, VirtualGrid, VirtualList, VirtualWindow,
};
use bevy::prelude::*;
use std::collections::HashMap;

const fn number(name: &'static str, default: Option<&'static str>) -> NativeProp {
    NativeProp {
        name,
        kind: NativePropKind::Number,
        required: default.is_none(),
        default,
    }
}

impl NativeUiComponent for VirtualList {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "VirtualList",
        props: &[number("itemHeight", None), number("overscan", Some("2"))],
        events: &[],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            item_height: props.number("itemHeight").unwrap() as f32,
            overscan: props.number("overscan").unwrap() as usize,
        }
    }
}

impl NativeUiComponent for VirtualGrid {
    const SPEC: NativeComponentSpec = NativeComponentSpec {
        name: "VirtualGrid",
        props: &[
            number("rowHeight", None),
            number("columns", None),
            number("overscan", Some("2")),
        ],
        events: &[],
        slots: &["default"],
    };
    fn from_props(props: &NativeProps) -> Self {
        Self {
            columns: props.number("columns").unwrap() as usize,
            row_height: props.number("rowHeight").unwrap() as f32,
            overscan: props.number("overscan").unwrap() as usize,
        }
    }
}

pub(crate) fn is_virtual(spec: NativeComponentSpec) -> bool {
    spec == VirtualList::SPEC || spec == VirtualGrid::SPEC
}

struct Cell {
    id: Entity,
    index: usize,
    item: UiValue,
}

#[derive(Component)]
pub(super) struct VirtualRows {
    template: Box<DeclarativeUiAsset>,
    context: DeclarativeUiBuildContext,
    window: Option<VirtualWindow>,
    previous: Option<std::sync::Arc<Vec<UiValue>>>,
    spacer: Option<Entity>,
    cells: HashMap<(Option<String>, usize), Cell>,
}

impl VirtualRows {
    pub(super) fn new(
        asset: &DeclarativeUiAsset,
        template: &DeclarativeUiNode,
        context: &DeclarativeUiBuildContext,
    ) -> Self {
        Self {
            template: Box::new(DeclarativeUiAsset {
                root: template.clone(),
                root_state: asset.root_state.clone(),
                root_computed: asset.root_computed.clone(),
            }),
            context: context.clone(),
            window: None,
            previous: None,
            spacer: None,
            cells: default(),
        }
    }
}

pub(super) fn sync(
    mut commands: Commands,
    values: Res<DeclarativeUiRuntimeValues>,
    mut views: Query<(
        Entity,
        &mut VirtualRows,
        &Node,
        &ComputedNode,
        &ScrollPosition,
        Option<&VirtualList>,
        Option<&VirtualGrid>,
    )>,
) {
    for (id, mut state, node, computed, scroll, list, grid) in &mut views {
        let VirtualRows {
            template,
            context,
            window,
            previous,
            spacer,
            cells,
        } = &mut *state;
        let DeclarativeUiNode::Template {
            for_each, children, ..
        } = &template.root
        else {
            continue;
        };
        let data =
            match source(&values, &for_each.source).or_else(|| context.resolve(&for_each.source)) {
                Some(UiValue::List(items)) => Some(items),
                _ => None,
            };
        let items = data.map(|items| items.as_slice()).unwrap_or_default();
        let mut height = computed.size().y * computed.inverse_scale_factor();
        if height <= 0.
            && let Val::Px(px) = node.height
        {
            height = px;
        }
        let next = match (list, grid) {
            (Some(list), _) => list.window(items.len(), scroll.0.y, height),
            (_, Some(grid)) => grid.window(items.len(), scroll.0.y, height),
            _ => continue,
        };
        let layout_changed = window.as_ref() != Some(&next);
        let same_data = match (previous.as_ref(), data) {
            (Some(old), Some(new)) => std::sync::Arc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        };
        if !layout_changed && same_data {
            continue;
        }
        *previous = data.cloned();
        if window
            .as_ref()
            .is_none_or(|old| old.content_height != next.content_height)
        {
            let extent = Node {
                width: Val::Px(1.),
                height: Val::Px(next.content_height),
                flex_shrink: 0.,
                ..default()
            };
            if let Some(spacer) = *spacer {
                commands.entity(spacer).insert(extent);
            } else {
                *spacer = Some(commands.spawn((extent, Pickable::IGNORE, ChildOf(id))).id());
            }
        }
        let mut old = std::mem::take(cells);
        let mut counts = HashMap::new();
        let mut order = Vec::new();
        for index in next.range.clone() {
            let item = &items[index];
            let row = context.with_template_iteration(
                item.clone(),
                &for_each.item_alias,
                for_each.index_alias.as_deref(),
                index,
            );
            let key = for_each
                .key_expr
                .as_deref()
                .and_then(|path| row.string(path));
            let count = counts.entry(key.clone()).or_insert(0usize);
            *count += 1;
            let key = (key, *count);
            if let Some(mut cell) = old.remove(&key) {
                if cell.item == *item && (cell.index == index || for_each.index_alias.is_none()) {
                    if cell.index != index || layout_changed {
                        commands.entity(cell.id).insert(next.cell(index));
                    }
                    cell.index = index;
                    order.push(cell.id);
                    cells.insert(key, cell);
                    continue;
                }
                commands.entity(cell.id).try_despawn();
            }
            let mut cell = commands.spawn((next.cell(index), ChildOf(id)));
            cell.with_children(|parent| {
                spawn_declarative_ui_tree_inner(
                    parent,
                    template,
                    &children[0],
                    row,
                    None,
                    false,
                    false,
                );
            });
            order.push(cell.id());
            cells.insert(
                key,
                Cell {
                    id: cell.id(),
                    index,
                    item: item.clone(),
                },
            );
        }
        for cell in old.into_values() {
            commands.entity(cell.id).try_despawn();
        }
        if !order.is_empty() {
            commands.entity(id).insert_children(1, &order);
        }
        *window = Some(next);
    }
}

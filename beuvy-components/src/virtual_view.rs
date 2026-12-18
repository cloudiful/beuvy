use bevy::prelude::*;
use std::ops::Range;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Node, ScrollPosition)]
pub struct VirtualList {
    pub item_height: f32,
    pub overscan: usize,
}

impl VirtualList {
    pub fn window(self, count: usize, offset: f32, viewport: f32) -> VirtualWindow {
        VirtualGrid {
            columns: 1,
            row_height: self.item_height,
            overscan: self.overscan,
        }
        .window(count, offset, viewport)
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Node, ScrollPosition)]
pub struct VirtualGrid {
    pub columns: usize,
    pub row_height: f32,
    pub overscan: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VirtualWindow {
    pub range: Range<usize>,
    pub content_height: f32,
    pub columns: usize,
    pub row_height: f32,
}

impl VirtualGrid {
    pub fn window(self, count: usize, offset: f32, viewport: f32) -> VirtualWindow {
        let columns = self.columns.clamp(1, 128);
        let row_height = self.row_height.clamp(1., 65536.).max(1.);
        let rows = count.div_ceil(columns);
        let content_height = rows as f32 * row_height;
        let height = viewport.max(0.);
        let offset = offset.clamp(0., (content_height - height).max(0.));
        let overscan = self.overscan.min(64);
        let first = ((offset / row_height).floor() as usize).saturating_sub(overscan);
        let end = (((offset + height) / row_height).ceil() as usize).saturating_add(overscan);
        let start = first.saturating_mul(columns).min(count);
        let end = end.saturating_mul(columns).min(count);
        VirtualWindow {
            range: start..end,
            content_height,
            columns,
            row_height,
        }
    }
}

impl VirtualWindow {
    pub fn cell(&self, index: usize) -> Node {
        let width = 100. / self.columns as f32;
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px((index / self.columns) as f32 * self.row_height),
            left: Val::Percent((index % self.columns) as f32 * width),
            width: Val::Percent(width),
            height: Val::Px(self.row_height),
            ..default()
        }
    }
}

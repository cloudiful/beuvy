use bevy::prelude::*;
use bevy::text::ComputedTextBlock;
use parley::editing::{Cursor, Selection};
use parley::layout::{Affinity, Layout};
use parley::BoundingBox;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct InputCaretRect {
    pub x: f32,
    pub top: f32,
    pub height: f32,
}

#[derive(Resource, Default)]
pub(crate) struct InputTextEngine;

impl InputTextEngine {
    pub(crate) fn layout<'a>(
        &self,
        block: &'a ComputedTextBlock,
        inverse_scale_factor: f32,
    ) -> InputTextLayout<'a> {
        let layout = block.buffer();
        InputTextLayout {
            layout,
            inverse_scale_factor,
        }
    }

    pub(crate) fn hit_byte(
        &self,
        block: &ComputedTextBlock,
        inverse_scale_factor: f32,
        x: f32,
        y: f32,
    ) -> usize {
        let layout = self.layout(block, inverse_scale_factor);
        let physical_x = x.max(0.0) / inverse_scale_factor;
        let physical_y = y.max(0.0) / inverse_scale_factor;
        let cursor = Cursor::from_point(layout.layout, physical_x, physical_y);
        if x <= 0.0 { 0 } else { cursor.index() }
    }

    pub(crate) fn move_byte_vertically(
        &self,
        block: &ComputedTextBlock,
        inverse_scale_factor: f32,
        byte: usize,
        preferred_x: Option<f32>,
        direction: i32,
    ) -> Option<(usize, f32)> {
        if direction == 0 {
            return Some((byte, preferred_x.unwrap_or(0.0)));
        }
        let layout = self.layout(block, inverse_scale_factor);
        layout.move_byte_vertically(byte, preferred_x, direction)
    }
}

pub(crate) struct InputTextLayout<'a> {
    layout: &'a Layout<bevy::text::TextBrush>,
    inverse_scale_factor: f32,
}

impl InputTextLayout<'_> {
    pub(crate) fn caret_rect(&self, byte: usize) -> InputCaretRect {
        let cursor = Cursor::from_byte_index(self.layout, byte, Affinity::Downstream);
        let rect = cursor.geometry(self.layout, 0.0);
        bounding_box_to_caret_rect(rect, self.inverse_scale_factor)
    }

    pub(crate) fn move_byte_vertically(
        &self,
        byte: usize,
        preferred_x: Option<f32>,
        direction: i32,
    ) -> Option<(usize, f32)> {
        let selection = Selection::from_byte_index(
            self.layout,
            byte,
            Affinity::Downstream,
        );
        let current = self.caret_rect(byte);
        if current.height <= 0.0 {
            return None;
        }
        let preferred_x = preferred_x.unwrap_or(current.x);
        let moved = if direction < 0 {
            selection.previous_line(self.layout, false)
        } else {
            selection.next_line(self.layout, false)
        };
        let next_byte = moved.focus().index();
        if next_byte == byte {
            return None;
        }
        Some((next_byte, preferred_x))
    }

    pub(crate) fn selection_rects(&self, start: usize, end: usize) -> Vec<(f32, f32, f32, f32)> {
        if start >= end {
            return Vec::new();
        }
        let selection = Selection::new(
            Cursor::from_byte_index(self.layout, start, Affinity::Downstream),
            Cursor::from_byte_index(self.layout, end, Affinity::Downstream),
        );
        selection
            .geometry(self.layout)
            .into_iter()
            .map(|(rect, _)| bounding_box_to_rect_tuple(rect, self.inverse_scale_factor))
            .collect()
    }

    pub(crate) fn size(&self) -> Vec2 {
        Vec2::new(
            self.layout.width() * self.inverse_scale_factor,
            self.layout.height() * self.inverse_scale_factor,
        )
    }
}

pub(crate) fn scroll_caret_rect(rect: InputCaretRect, scroll: Vec2) -> InputCaretRect {
    InputCaretRect {
        x: rect.x - scroll.x,
        top: rect.top - scroll.y,
        height: rect.height,
    }
}

pub(crate) fn scroll_selection_rects(
    rects: &[(f32, f32, f32, f32)],
    scroll: Vec2,
) -> Vec<(f32, f32, f32, f32)> {
    rects
        .iter()
        .map(|(left, top, width, height)| (left - scroll.x, top - scroll.y, *width, *height))
        .collect()
}

fn bounding_box_to_caret_rect(rect: BoundingBox, inverse_scale_factor: f32) -> InputCaretRect {
    InputCaretRect {
        x: rect.x0 as f32 * inverse_scale_factor,
        top: rect.y0 as f32 * inverse_scale_factor,
        height: rect.height() as f32 * inverse_scale_factor,
    }
}

fn bounding_box_to_rect_tuple(
    rect: BoundingBox,
    inverse_scale_factor: f32,
) -> (f32, f32, f32, f32) {
    (
        rect.x0 as f32 * inverse_scale_factor,
        rect.y0 as f32 * inverse_scale_factor,
        rect.width() as f32 * inverse_scale_factor,
        rect.height() as f32 * inverse_scale_factor,
    )
}

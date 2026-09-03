use crate::ast::DeclarativeNodeStyle;
use beuvy_runtime::utility::{UtilityGridAutoFlow, UtilityGridPlacement, UtilityGridTrack};
use bevy::prelude::*;
use bevy::ui::{GridAutoFlow, GridPlacement, GridTrack, RepeatedGridTrack};

pub(crate) fn apply_grid_style(mut node: Node, style: &DeclarativeNodeStyle) -> Node {
    if let Some(value) = style.grid_auto_flow {
        node.grid_auto_flow = match value {
            UtilityGridAutoFlow::Row => GridAutoFlow::Row,
            UtilityGridAutoFlow::Column => GridAutoFlow::Column,
            UtilityGridAutoFlow::RowDense => GridAutoFlow::RowDense,
            UtilityGridAutoFlow::ColumnDense => GridAutoFlow::ColumnDense,
        };
    }
    if let Some(tracks) = &style.grid_template_columns {
        node.grid_template_columns = grid_tracks_to_repeated(tracks);
    }
    if let Some(tracks) = &style.grid_template_rows {
        node.grid_template_rows = grid_tracks_to_repeated(tracks);
    }
    if let Some(placement) = &style.grid_column {
        node.grid_column = grid_placement_to_bevy(placement);
    }
    if let Some(placement) = &style.grid_row {
        node.grid_row = grid_placement_to_bevy(placement);
    }
    node
}

pub(crate) fn merge_grid_styles(
    base: &mut DeclarativeNodeStyle,
    override_style: &DeclarativeNodeStyle,
) {
    if override_style.grid_auto_flow.is_some() {
        base.grid_auto_flow = override_style.grid_auto_flow;
    }
    if override_style.grid_template_columns.is_some() {
        base.grid_template_columns = override_style.grid_template_columns.clone();
    }
    if override_style.grid_template_rows.is_some() {
        base.grid_template_rows = override_style.grid_template_rows.clone();
    }
    if override_style.grid_column.is_some() {
        base.grid_column = override_style.grid_column.clone();
    }
    if override_style.grid_row.is_some() {
        base.grid_row = override_style.grid_row.clone();
    }
}

fn grid_tracks_to_repeated(tracks: &[UtilityGridTrack]) -> Vec<RepeatedGridTrack> {
    tracks
        .iter()
        .map(|track| match track {
            UtilityGridTrack::Px(value) => GridTrack::px(*value),
            UtilityGridTrack::Percent(value) => GridTrack::percent(*value),
            UtilityGridTrack::Fr(value) => GridTrack::fr(*value),
            UtilityGridTrack::Flex(value) => GridTrack::flex(*value),
            UtilityGridTrack::Auto => GridTrack::auto(),
        })
        .collect()
}

fn grid_placement_to_bevy(placement: &UtilityGridPlacement) -> GridPlacement {
    match (placement.start, placement.end, placement.span) {
        (Some(start), Some(end), _) => GridPlacement::start_end(start, end),
        (Some(start), None, Some(span)) => GridPlacement::start_span(start, span),
        (None, Some(end), Some(span)) => GridPlacement::end_span(end, span),
        (Some(start), None, None) => GridPlacement::start(start),
        (None, Some(end), None) => GridPlacement::end(end),
        (None, None, Some(span)) => GridPlacement::span(span),
        (None, None, None) => GridPlacement::DEFAULT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use beuvy_runtime::utility::{UtilityGridPlacement, UtilityGridTrack};
    use bevy::ui::{GridAutoFlow, GridPlacement};

    #[test]
    fn grid_tracks_conversion_to_repeated() {
        let style = DeclarativeNodeStyle {
            grid_template_columns: Some(vec![
                UtilityGridTrack::Px(100.0),
                UtilityGridTrack::Flex(1.0),
                UtilityGridTrack::Auto,
            ]),
            ..Default::default()
        };
        let node = apply_grid_style(Node::default(), &style);
        assert_eq!(node.grid_template_columns.len(), 3);
        // first track should be px 100, second flex 1, third auto
    }

    #[test]
    fn grid_auto_flow_mapping() {
        let style = DeclarativeNodeStyle {
            grid_auto_flow: Some(UtilityGridAutoFlow::ColumnDense),
            ..Default::default()
        };
        let node = apply_grid_style(Node::default(), &style);
        assert_eq!(node.grid_auto_flow, GridAutoFlow::ColumnDense);
    }

    #[test]
    fn grid_placement_start_span() {
        let style = DeclarativeNodeStyle {
            grid_column: Some(UtilityGridPlacement {
                start: Some(1),
                end: None,
                span: Some(2),
            }),
            ..Default::default()
        };
        let node = apply_grid_style(Node::default(), &style);
        assert_eq!(node.grid_column, GridPlacement::start_span(1, 2));
    }

    #[test]
    fn grid_placement_merge_preserves() {
        let mut base = DeclarativeNodeStyle {
            grid_column: Some(UtilityGridPlacement {
                start: Some(2),
                end: None,
                span: None,
            }),
            ..Default::default()
        };
        let over = DeclarativeNodeStyle {
            grid_column: Some(UtilityGridPlacement {
                start: Some(1),
                end: None,
                span: Some(3),
            }),
            ..Default::default()
        };
        merge_grid_styles(&mut base, &over);
        // override should replace whole placement (since it's Some)
        assert_eq!(
            base.grid_column,
            Some(UtilityGridPlacement {
                start: Some(1),
                end: None,
                span: Some(3)
            })
        );
    }

    #[test]
    fn grid_template_rows_mapping() {
        let style = DeclarativeNodeStyle {
            grid_template_rows: Some(vec![
                UtilityGridTrack::Percent(50.0),
                UtilityGridTrack::Flex(2.0),
            ]),
            ..Default::default()
        };
        let node = apply_grid_style(Node::default(), &style);
        assert_eq!(node.grid_template_rows.len(), 2);
    }
}

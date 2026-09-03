use crate::utility::{ParseUtilityError, UtilityGridAutoFlow, UtilityGridTrack, UtilityStylePatch};

pub(super) fn apply_grid_utility_token(
    token: &str,
    patch: &mut UtilityStylePatch,
) -> Result<bool, ParseUtilityError> {
    // grid-cols-
    if let Some(suffix) = token.strip_prefix("grid-cols-") {
        return handle_grid_template(token, suffix, true, patch);
    }
    if let Some(suffix) = token.strip_prefix("grid-rows-") {
        return handle_grid_template(token, suffix, false, patch);
    }

    match token {
        "grid-flow-row" => {
            patch.grid_auto_flow = Some(UtilityGridAutoFlow::Row);
            return Ok(true);
        }
        "grid-flow-col" => {
            patch.grid_auto_flow = Some(UtilityGridAutoFlow::Column);
            return Ok(true);
        }
        "grid-flow-row-dense" => {
            patch.grid_auto_flow = Some(UtilityGridAutoFlow::RowDense);
            return Ok(true);
        }
        "grid-flow-col-dense" => {
            patch.grid_auto_flow = Some(UtilityGridAutoFlow::ColumnDense);
            return Ok(true);
        }
        _ => {}
    }

    if let Some(suffix) = token.strip_prefix("col-span-") {
        let span = parse_span(token, suffix)?;
        let placement = patch.grid_column.get_or_insert_with(Default::default);
        placement.span = Some(span);
        return Ok(true);
    }
    if let Some(suffix) = token.strip_prefix("row-span-") {
        let span = parse_span(token, suffix)?;
        let placement = patch.grid_row.get_or_insert_with(Default::default);
        placement.span = Some(span);
        return Ok(true);
    }
    if let Some(suffix) = token.strip_prefix("col-start-") {
        let start = parse_grid_index(token, suffix)?;
        let placement = patch.grid_column.get_or_insert_with(Default::default);
        placement.start = Some(start);
        return Ok(true);
    }
    if let Some(suffix) = token.strip_prefix("col-end-") {
        let end = parse_grid_index(token, suffix)?;
        let placement = patch.grid_column.get_or_insert_with(Default::default);
        placement.end = Some(end);
        return Ok(true);
    }
    if let Some(suffix) = token.strip_prefix("row-start-") {
        let start = parse_grid_index(token, suffix)?;
        let placement = patch.grid_row.get_or_insert_with(Default::default);
        placement.start = Some(start);
        return Ok(true);
    }
    if let Some(suffix) = token.strip_prefix("row-end-") {
        let end = parse_grid_index(token, suffix)?;
        let placement = patch.grid_row.get_or_insert_with(Default::default);
        placement.end = Some(end);
        return Ok(true);
    }

    Ok(false)
}

fn handle_grid_template(
    token: &str,
    suffix: &str,
    is_columns: bool,
    patch: &mut UtilityStylePatch,
) -> Result<bool, ParseUtilityError> {
    // arbitrary branch: suffix starts with '['
    if suffix.starts_with('[') {
        if !suffix.ends_with(']') {
            return Err(ParseUtilityError::new(token, "unclosed arbitrary value"));
        }
        let inner = &suffix[1..suffix.len() - 1];
        if inner.trim().is_empty() {
            return Err(ParseUtilityError::new(token, "empty grid template"));
        }
        // check for malformed arbitrary like containing '[' or ']' inside?
        if inner.contains('[') || inner.contains(']') {
            return Err(ParseUtilityError::new(token, "malformed arbitrary value"));
        }
        let tracks = parse_grid_tracks(token, inner)?;
        if is_columns {
            patch.grid_template_columns = Some(tracks);
        } else {
            patch.grid_template_rows = Some(tracks);
        }
        return Ok(true);
    }

    // numeric case
    if suffix.is_empty() {
        return Err(ParseUtilityError::new(token, "invalid grid template value"));
    }
    // If suffix contains brackets or '_' or other invalid chars, it would have been handled above for arbitrary,
    // otherwise we try to parse as integer. Any non-integer should error fail-fast.
    // Also reject if suffix contains any non-digit characters (except leading '-')
    // But since we already handled arbitrary, this path should be strictly integer
    let n: u16 = suffix
        .parse()
        .map_err(|_| ParseUtilityError::new(token, "invalid grid template value"))?;
    if n == 0 || n > 12 {
        return Err(ParseUtilityError::new(
            token,
            "grid template value must be between 1 and 12",
        ));
    }
    let tracks = vec![UtilityGridTrack::Flex(1.0); n as usize];
    if is_columns {
        patch.grid_template_columns = Some(tracks);
    } else {
        patch.grid_template_rows = Some(tracks);
    }
    Ok(true)
}

fn parse_grid_tracks(token: &str, inner: &str) -> Result<Vec<UtilityGridTrack>, ParseUtilityError> {
    // split by '_' as per spec
    // inner like "200px_1fr_auto"
    let parts: Vec<&str> = inner.split('_').collect();
    if parts.is_empty() {
        return Err(ParseUtilityError::new(token, "empty grid template"));
    }
    let mut tracks = Vec::new();
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            return Err(ParseUtilityError::new(token, "invalid grid track value"));
        }
        tracks.push(parse_single_grid_track(token, part)?);
    }
    if tracks.is_empty() {
        return Err(ParseUtilityError::new(token, "empty grid template"));
    }
    Ok(tracks)
}

fn parse_single_grid_track(token: &str, raw: &str) -> Result<UtilityGridTrack, ParseUtilityError> {
    if raw == "auto" {
        return Ok(UtilityGridTrack::Auto);
    }
    if let Some(num) = raw.strip_suffix("px") {
        let value = num
            .parse::<f32>()
            .map_err(|_| ParseUtilityError::new(token, "invalid grid track value"))?;
        if !value.is_finite() {
            return Err(ParseUtilityError::new(token, "invalid grid track value"));
        }
        return Ok(UtilityGridTrack::Px(value));
    }
    if let Some(num) = raw.strip_suffix('%') {
        let value = num
            .parse::<f32>()
            .map_err(|_| ParseUtilityError::new(token, "invalid grid track value"))?;
        if !value.is_finite() {
            return Err(ParseUtilityError::new(token, "invalid grid track value"));
        }
        return Ok(UtilityGridTrack::Percent(value));
    }
    if let Some(num) = raw.strip_suffix("fr") {
        if num.is_empty() {
            return Err(ParseUtilityError::new(token, "invalid grid track value"));
        }
        let value = num
            .parse::<f32>()
            .map_err(|_| ParseUtilityError::new(token, "invalid grid track value"))?;
        if !value.is_finite() || value <= 0.0 {
            return Err(ParseUtilityError::new(token, "invalid grid track value"));
        }
        // spec says fr uses zero-min flex semantics
        return Ok(UtilityGridTrack::Flex(value));
    }
    Err(ParseUtilityError::new(token, "invalid grid track value"))
}

fn parse_span(token: &str, suffix: &str) -> Result<u16, ParseUtilityError> {
    if suffix.is_empty() {
        return Err(ParseUtilityError::new(token, "invalid grid placement value"));
    }
    if suffix.starts_with('[') || suffix.ends_with(']') {
        return Err(ParseUtilityError::new(token, "malformed arbitrary value"));
    }
    if suffix.contains('_') || suffix.contains('[') || suffix.contains(']') {
        return Err(ParseUtilityError::new(token, "invalid grid placement value"));
    }
    let n: u16 = suffix
        .parse()
        .map_err(|_| ParseUtilityError::new(token, "invalid grid placement value"))?;
    if n == 0 || n > 12 {
        return Err(ParseUtilityError::new(
            token,
            "grid span value must be between 1 and 12",
        ));
    }
    Ok(n)
}

fn parse_grid_index(token: &str, suffix: &str) -> Result<i16, ParseUtilityError> {
    if suffix.is_empty() {
        return Err(ParseUtilityError::new(token, "invalid grid placement value"));
    }
    if suffix.starts_with('[') || suffix.ends_with(']') {
        return Err(ParseUtilityError::new(token, "malformed arbitrary value"));
    }
    if suffix.contains('_') || suffix.contains('[') || suffix.contains(']') {
        return Err(ParseUtilityError::new(token, "invalid grid placement value"));
    }
    let v: i16 = suffix
        .parse()
        .map_err(|_| ParseUtilityError::new(token, "invalid grid placement value"))?;
    if v == 0 {
        return Err(ParseUtilityError::new(
            token,
            "grid placement value cannot be zero",
        ));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utility::parse_utility_classes;

    #[test]
    fn grid_cols_numeric_creates_flex_tracks() {
        let patch = parse_utility_classes("grid-cols-3").expect("should parse");
        assert_eq!(
            patch.grid_template_columns,
            Some(vec![
                UtilityGridTrack::Flex(1.0),
                UtilityGridTrack::Flex(1.0),
                UtilityGridTrack::Flex(1.0)
            ])
        );
    }

    #[test]
    fn grid_cols_arbitrary_parses() {
        let patch = parse_utility_classes("grid-cols-[200px_1fr_auto]")
            .expect("should parse arbitrary");
        assert_eq!(
            patch.grid_template_columns,
            Some(vec![
                UtilityGridTrack::Px(200.0),
                UtilityGridTrack::Flex(1.0),
                UtilityGridTrack::Auto
            ])
        );
    }

    #[test]
    fn grid_rows_arbitrary_percent() {
        let patch =
            parse_utility_classes("grid-rows-[100px_50%_2fr]").expect("should parse rows arbitrary");
        assert_eq!(
            patch.grid_template_rows,
            Some(vec![
                UtilityGridTrack::Px(100.0),
                UtilityGridTrack::Percent(50.0),
                UtilityGridTrack::Flex(2.0)
            ])
        );
    }

    #[test]
    fn grid_flow_variants() {
        let patch = parse_utility_classes("grid-flow-col-dense").expect("should parse");
        assert_eq!(
            patch.grid_auto_flow,
            Some(UtilityGridAutoFlow::ColumnDense)
        );
    }

    #[test]
    fn placement_merge_preserves_start_when_span_added() {
        let patch = parse_utility_classes("col-start-1 col-span-2").expect("should parse");
        let placement = patch.grid_column.expect("grid_column should be set");
        assert_eq!(placement.start, Some(1));
        assert_eq!(placement.span, Some(2));
        assert_eq!(placement.end, None);
    }

    #[test]
    fn grid_template_out_of_range_fails() {
        assert!(parse_utility_classes("grid-cols-0").is_err());
        assert!(parse_utility_classes("grid-cols-13").is_err());
        assert!(parse_utility_classes("grid-rows-0").is_err());
    }

    #[test]
    fn grid_span_out_of_range_fails() {
        assert!(parse_utility_classes("col-span-0").is_err());
        assert!(parse_utility_classes("col-span-13").is_err());
        assert!(parse_utility_classes("row-span-0").is_err());
    }

    #[test]
    fn grid_placement_zero_fails() {
        assert!(parse_utility_classes("col-start-0").is_err());
        assert!(parse_utility_classes("col-end-0").is_err());
    }

    #[test]
    fn arbitrary_unclosed_and_empty_fails() {
        assert!(parse_utility_classes("grid-cols-[200px_1fr").is_err());
        assert!(parse_utility_classes("grid-cols-[]").is_err());
        assert!(parse_utility_classes("grid-cols-[  ]").is_err());
    }

    #[test]
    fn arbitrary_invalid_track_fails() {
        assert!(parse_utility_classes("grid-cols-[foo]").is_err());
        assert!(parse_utility_classes("grid-cols-[200px__1fr]").is_err());
    }
}

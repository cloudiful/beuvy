//! Time range and stepping domain types.
//!
//! Pure-`std` foundations for a future time picker. [`TimeRange`] owns
//! optional min/max clamping; [`TimeStep`] owns a positive millisecond step
//! aligned to midnight. No timezone handling.

use std::error::Error;
use std::fmt;

use super::time::TimeValue;

/// Milliseconds in one day (`24 h`).
pub const DAY_MILLISECONDS: u32 = 86_400_000;
/// Largest representable wall-clock instant (`23:59:59.999`).
const MAX_TIME_MILLISECONDS: u32 = 86_399_999;

/// Error for [`TimeRange`] construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeRangeError {
    /// `min` is strictly greater than `max`.
    InvertedRange,
}

impl fmt::Display for TimeRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvertedRange => write!(f, "invalid time range: min is after max"),
        }
    }
}

impl Error for TimeRangeError {}

/// Error for [`TimeStep`] construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeStepError {
    /// Step is zero.
    ZeroStep,
    /// Step exceeds one day (`86_400_000 ms`).
    ExceedsDay,
}

impl fmt::Display for TimeStepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroStep => write!(f, "invalid time step: expected a positive step"),
            Self::ExceedsDay => write!(f, "invalid time step: expected at most 86400000 ms"),
        }
    }
}

impl Error for TimeStepError {}

fn to_millis(value: TimeValue) -> u32 {
    let secs = u32::from(value.hour()) * 3_600
        + u32::from(value.minute()) * 60
        + u32::from(value.second());
    secs.saturating_mul(1_000)
        .saturating_add(u32::from(value.millisecond()))
}

fn from_millis_capped(millis: u32, fallback: TimeValue) -> TimeValue {
    let capped = millis.min(MAX_TIME_MILLISECONDS);
    let hour = (capped / 3_600_000) as u8;
    let minute = ((capped % 3_600_000) / 60_000) as u8;
    let second = ((capped % 60_000) / 1_000) as u8;
    let milli = (capped % 1_000) as u16;
    match TimeValue::new(hour, minute, second, milli) {
        Ok(value) => value,
        // Unreachable for capped input; return the valid input instead of panicking.
        Err(_) => fallback,
    }
}

/// Optional min/max time bound; `None` means unbounded on that end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeRange {
    min: Option<TimeValue>,
    max: Option<TimeValue>,
}

impl TimeRange {
    /// Unbounded range: every time is contained and `clamp` is identity.
    #[must_use]
    pub fn unbounded() -> Self {
        Self {
            min: None,
            max: None,
        }
    }

    /// Creates a range; rejects `min > max`.
    ///
    /// # Errors
    ///
    /// [`TimeRangeError::InvertedRange`] when both bounds exist and `min > max`.
    pub fn new(min: Option<TimeValue>, max: Option<TimeValue>) -> Result<Self, TimeRangeError> {
        if let (Some(lo), Some(hi)) = (min, max) {
            if lo > hi {
                return Err(TimeRangeError::InvertedRange);
            }
        }
        Ok(Self { min, max })
    }

    /// Lower bound, or `None` when unbounded below.
    #[must_use]
    pub fn min(self) -> Option<TimeValue> {
        self.min
    }

    /// Upper bound, or `None` when unbounded above.
    #[must_use]
    pub fn max(self) -> Option<TimeValue> {
        self.max
    }

    /// Whether `time` lies within `[min, max]` (unbounded ends always pass).
    #[must_use]
    pub fn contains(self, time: TimeValue) -> bool {
        if let Some(lo) = self.min {
            if time < lo {
                return false;
            }
        }
        if let Some(hi) = self.max {
            if time > hi {
                return false;
            }
        }
        true
    }

    /// Clamps `time` to the range; unbounded ends keep the input value.
    #[must_use]
    pub fn clamp(self, time: TimeValue) -> TimeValue {
        if let Some(lo) = self.min {
            if time < lo {
                return lo;
            }
        }
        if let Some(hi) = self.max {
            if time > hi {
                return hi;
            }
        }
        time
    }
}

/// Positive millisecond step aligned to midnight.
///
/// Valid steps are `1..=86_400_000` ms; the default is `60_000` ms (1 min).
/// [`TimeStep::is_aligned`] reports midnight alignment
/// (`millis_since_midnight % step == 0`). [`TimeStep::next`] and
/// [`TimeStep::previous`] saturate at `23:59:59.999` / `00:00` and never wrap.
/// A full-day step (`86_400_000`) therefore maps `00:00` forward to
/// `23:59:59.999` and any time backward to `00:00`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeStep {
    millis: u32,
}

impl TimeStep {
    /// Maximum step: one day in milliseconds.
    pub const MAX_MILLISECONDS: u32 = DAY_MILLISECONDS;
    /// Default step: one minute in milliseconds.
    pub const DEFAULT_MILLISECONDS: u32 = 60_000;

    /// Creates a step in `1..=86_400_000` ms.
    ///
    /// # Errors
    ///
    /// [`TimeStepError::ZeroStep`] for `0`,
    /// [`TimeStepError::ExceedsDay`] above `86_400_000`.
    pub fn new(millis: u32) -> Result<Self, TimeStepError> {
        if millis == 0 {
            return Err(TimeStepError::ZeroStep);
        }
        if millis > DAY_MILLISECONDS {
            return Err(TimeStepError::ExceedsDay);
        }
        Ok(Self { millis })
    }

    /// Step length in milliseconds.
    #[must_use]
    pub fn milliseconds(self) -> u32 {
        self.millis
    }

    /// Whether `time` sits on the midnight-aligned grid.
    #[must_use]
    pub fn is_aligned(self, time: TimeValue) -> bool {
        to_millis(time) % self.millis == 0
    }

    /// Next grid instant after `time`, saturating at `23:59:59.999`.
    ///
    /// Already-aligned inputs still advance one full step.
    #[must_use]
    pub fn next(self, time: TimeValue) -> TimeValue {
        let target = to_millis(time)
            .saturating_add(self.millis)
            .min(MAX_TIME_MILLISECONDS);
        from_millis_capped(target, time)
    }

    /// Previous grid instant before `time`, saturating at `00:00`.
    ///
    /// Already-aligned inputs still retreat one full step.
    #[must_use]
    pub fn previous(self, time: TimeValue) -> TimeValue {
        let target = to_millis(time).saturating_sub(self.millis);
        from_millis_capped(target, time)
    }
}

impl Default for TimeStep {
    /// One minute (`60_000 ms`).
    fn default() -> Self {
        Self { millis: 60_000 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(iso: &str) -> TimeValue {
        TimeValue::from_iso(iso).unwrap()
    }

    #[test]
    fn step_bounds_and_default() {
        assert_eq!(TimeStep::new(0), Err(TimeStepError::ZeroStep));
        assert_eq!(TimeStep::new(86_400_001), Err(TimeStepError::ExceedsDay));
        assert!(TimeStep::new(1).is_ok());
        assert!(TimeStep::new(86_400_000).is_ok());
        assert_eq!(TimeStep::default().milliseconds(), 60_000);
        assert_eq!(TimeStep::MAX_MILLISECONDS, 86_400_000);
    }

    #[test]
    fn alignment_uses_midnight_grid() {
        let hour = TimeStep::new(3_600_000).unwrap();
        assert!(hour.is_aligned(time("09:00")));
        assert!(!hour.is_aligned(time("09:30")));
        assert!(TimeStep::default().is_aligned(time("09:30")));
        assert!(!TimeStep::default().is_aligned(time("09:30:05")));
    }

    #[test]
    fn next_previous_advance_and_saturate() {
        let step = TimeStep::new(60_000).unwrap();
        assert_eq!(step.next(time("09:30")), time("09:31"));
        assert_eq!(step.previous(time("09:30")), time("09:29"));
        // Aligned inputs still move a full step.
        assert_eq!(step.next(time("09:30:05")), time("09:31:05"));
        assert_eq!(step.previous(time("00:00")), time("00:00"));
        assert_eq!(step.next(time("23:59:59.999")), time("23:59:59.999"));
        assert_eq!(step.previous(time("00:00:30")), time("00:00"));
    }

    #[test]
    fn full_day_step_boundary_semantics() {
        let day = TimeStep::new(86_400_000).unwrap();
        assert!(day.is_aligned(time("00:00")));
        assert!(!day.is_aligned(time("12:00")));
        // Saturates instead of wrapping to the next day.
        assert_eq!(day.next(time("00:00")), time("23:59:59.999"));
        assert_eq!(day.previous(time("12:00")), time("00:00"));
        assert_eq!(day.previous(time("00:00")), time("00:00"));
    }

    #[test]
    fn range_rejects_inverted_and_clamps() {
        assert_eq!(
            TimeRange::new(Some(time("10:00")), Some(time("09:00"))),
            Err(TimeRangeError::InvertedRange)
        );
        let range = TimeRange::new(Some(time("09:00")), Some(time("10:00"))).unwrap();
        assert!(range.contains(time("09:00")));
        assert!(!range.contains(time("08:59")));
        assert_eq!(range.clamp(time("08:00")), time("09:00"));
        assert_eq!(range.clamp(time("11:00")), time("10:00"));
        let open = TimeRange::new(None, Some(time("10:00"))).unwrap();
        assert_eq!(open.clamp(time("00:00")), time("00:00"));
        assert!(TimeRange::unbounded().contains(time("23:59:59.999")));
    }
}

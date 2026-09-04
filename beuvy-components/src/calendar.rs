//! Month grid, weekday, and date-range domain types.
//!
//! Pure-`std` foundations for a future date picker. No widget or timezone.

use std::error::Error;
use std::fmt;

use super::date::DateValue;

/// Monday-first weekday; declaration order is the sort order (`Monday = 0` .. `Sunday = 6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// Offset from Monday: `Monday = 0` .. `Sunday = 6`.
    #[must_use]
    pub fn index_from_monday(self) -> u8 {
        match self {
            Self::Monday => 0,
            Self::Tuesday => 1,
            Self::Wednesday => 2,
            Self::Thursday => 3,
            Self::Friday => 4,
            Self::Saturday => 5,
            Self::Sunday => 6,
        }
    }
}

/// Error for [`CalendarMonth`] and [`DateRange`] construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarError {
    /// Year outside `1..=9999`.
    InvalidYear,
    /// Month outside `1..=12`.
    InvalidMonth,
    /// `min` is strictly greater than `max`.
    InvertedRange,
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidYear => "invalid calendar year: expected 1..=9999",
            Self::InvalidMonth => "invalid calendar month: expected 1..=12",
            Self::InvertedRange => "invalid date range: min is after max",
        })
    }
}

impl Error for CalendarError {}

fn month_len(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Proleptic-Gregorian weekday via Sakamoto's table (Sunday = 0 internally).
fn weekday_of(year: u16, month: u8, day: u8) -> Weekday {
    const TABLE: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = u32::from(year);
    if month < 3 {
        y = y.saturating_sub(1);
    }
    let dow = (y + y / 4 - y / 100 + y / 400 + TABLE[usize::from(month - 1)] + u32::from(day)) % 7;
    match (dow + 6) % 7 {
        0 => Weekday::Monday,
        1 => Weekday::Tuesday,
        2 => Weekday::Wednesday,
        3 => Weekday::Thursday,
        4 => Weekday::Friday,
        5 => Weekday::Saturday,
        _ => Weekday::Sunday,
    }
}

/// Validated month (`year 1..=9999`, `month 1..=12`); edge navigation returns `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CalendarMonth {
    year: u16,
    month: u8,
}

impl CalendarMonth {
    /// Creates a month after validating year and month.
    ///
    /// # Errors
    /// [`CalendarError::InvalidYear`] / [`CalendarError::InvalidMonth`] on bad input.
    pub fn new(year: u16, month: u8) -> Result<Self, CalendarError> {
        if year == 0 || year > 9999 {
            return Err(CalendarError::InvalidYear);
        }
        if !(1..=12).contains(&month) {
            return Err(CalendarError::InvalidMonth);
        }
        Ok(Self { year, month })
    }

    /// Linear month index `0..9999*12`.
    fn index(self) -> u32 {
        (u32::from(self.year) - 1).saturating_mul(12) + u32::from(self.month - 1)
    }

    /// Month from a linear index; `None` outside `0..9999*12`.
    fn from_index(index: u32) -> Option<Self> {
        if index >= 9999 * 12 {
            return None;
        }
        Self::new((index / 12 + 1) as u16, (index % 12 + 1) as u8).ok()
    }

    /// Year in `1..=9999`.
    #[must_use]
    pub fn year(self) -> u16 {
        self.year
    }

    /// Month in `1..=12`.
    #[must_use]
    pub fn month(self) -> u8 {
        self.month
    }

    /// Days in this month (leap aware).
    #[must_use]
    pub fn days_in_month(self) -> u8 {
        month_len(self.year, self.month)
    }

    /// Weekday of the 1st; numeric offset is [`Weekday::index_from_monday`] (`Monday = 0`).
    #[must_use]
    pub fn first_weekday(self) -> Weekday {
        weekday_of(self.year, self.month, 1)
    }

    /// Previous month, or `None` at `0001-01`.
    #[must_use]
    pub fn previous(self) -> Option<Self> {
        Self::from_index(self.index().checked_sub(1)?)
    }

    /// Next month, or `None` at `9999-12`.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        Self::from_index(self.index().checked_add(1)?)
    }

    /// Fixed 6x7 Monday-first grid; outside-month cells are `None`, no cross-month dates.
    #[must_use]
    pub fn cells(self) -> [Option<u8>; 42] {
        let mut grid = [None; 42];
        let offset = usize::from(self.first_weekday().index_from_monday());
        let days = usize::from(self.days_in_month());
        for (index, slot) in grid.iter_mut().enumerate() {
            if index >= offset && index < offset + days {
                *slot = Some((index - offset + 1) as u8);
            }
        }
        grid
    }
}

/// Optional min/max date bound; `None` means unbounded on that end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    min: Option<DateValue>,
    max: Option<DateValue>,
}

impl DateRange {
    /// Unbounded range: `contains` always passes, `clamp` is identity.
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
    /// [`CalendarError::InvertedRange`] when both bounds exist and `min > max`.
    pub fn new(min: Option<DateValue>, max: Option<DateValue>) -> Result<Self, CalendarError> {
        if let (Some(lo), Some(hi)) = (min, max) {
            if lo > hi {
                return Err(CalendarError::InvertedRange);
            }
        }
        Ok(Self { min, max })
    }

    /// Lower bound, or `None` when unbounded below.
    #[must_use]
    pub fn min(self) -> Option<DateValue> {
        self.min
    }

    /// Upper bound, or `None` when unbounded above.
    #[must_use]
    pub fn max(self) -> Option<DateValue> {
        self.max
    }

    /// Whether `date` lies within `[min, max]` (unbounded ends always pass).
    #[must_use]
    pub fn contains(self, date: DateValue) -> bool {
        !self.min.is_some_and(|lo| date < lo) && !self.max.is_some_and(|hi| date > hi)
    }

    /// Clamps `date` to the range; unbounded ends keep the input.
    #[must_use]
    pub fn clamp(self, date: DateValue) -> DateValue {
        if let Some(lo) = self.min.filter(|lo| date < *lo) {
            return lo;
        }
        if let Some(hi) = self.max.filter(|hi| date > *hi) {
            return hi;
        }
        date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn month(year: u16, month: u8) -> CalendarMonth {
        CalendarMonth::new(year, month).unwrap()
    }
    fn date(iso: &str) -> DateValue {
        DateValue::from_iso(iso).unwrap()
    }
    #[test]
    fn month_bounds_and_lengths_cover_leap_rules() {
        assert_eq!(CalendarMonth::new(0, 1), Err(CalendarError::InvalidYear));
        assert_eq!(CalendarMonth::new(1, 0), Err(CalendarError::InvalidMonth));
        assert_eq!(CalendarMonth::new(1, 13), Err(CalendarError::InvalidMonth));
        for (y, m, days) in [(2024, 2, 29), (2023, 2, 28), (2000, 2, 29), (1900, 2, 28)] {
            assert_eq!(month(y, m).days_in_month(), days);
        }
        assert_eq!(month(2024, 4).days_in_month(), 30);
    }
    #[test]
    fn known_weekdays_match_gregorian_calendar() {
        assert_eq!(month(2024, 1).first_weekday(), Weekday::Monday);
        assert_eq!(weekday_of(2024, 2, 29), Weekday::Thursday);
        assert_eq!(month(2024, 2).first_weekday(), Weekday::Thursday);
        assert_eq!(Weekday::Monday.index_from_monday(), 0);
        assert_eq!(Weekday::Sunday.index_from_monday(), 6);
    }
    #[test]
    fn cells_use_fixed_42_monday_first_grid() {
        let cells = month(2024, 1).cells();
        assert_eq!(cells[0], Some(1));
        assert_eq!(cells[30], Some(31));
        assert!(cells[31..].iter().all(|c| c.is_none()));
        let feb = month(2024, 2).cells();
        assert_eq!(&feb[0..3], &[None, None, None]);
        assert_eq!(feb[3], Some(1));
        assert_eq!(feb[3 + 29 - 1], Some(29));
        assert_eq!(feb.iter().filter_map(|c| *c).count(), 29);
    }
    #[test]
    fn navigation_stops_at_domain_edges() {
        assert_eq!(month(1, 1).previous(), None);
        assert_eq!(month(9999, 12).next(), None);
        assert_eq!(month(2024, 1).previous(), Some(month(2023, 12)));
        assert_eq!(month(2023, 12).next(), Some(month(2024, 1)));
        assert_eq!(month(9999, 11).next(), Some(month(9999, 12)));
    }
    #[test]
    fn date_range_rejects_inverted_and_clamps() {
        assert_eq!(
            DateRange::new(Some(date("2024-02-01")), Some(date("2024-01-01"))),
            Err(CalendarError::InvertedRange)
        );
        let range = DateRange::new(Some(date("2024-01-10")), Some(date("2024-01-20"))).unwrap();
        assert!(range.contains(date("2024-01-10")) && range.contains(date("2024-01-20")));
        assert!(!range.contains(date("2024-01-09")));
        assert_eq!(range.clamp(date("2024-01-01")), date("2024-01-10"));
        assert_eq!(range.clamp(date("2024-02-01")), date("2024-01-20"));
        let open = DateRange::new(None, Some(date("2024-01-20"))).unwrap();
        assert_eq!(open.clamp(date("2023-01-01")), date("2023-01-01"));
        assert!(DateRange::unbounded().contains(date("0001-01-01")));
    }
}

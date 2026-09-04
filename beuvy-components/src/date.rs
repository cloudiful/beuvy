//! Strict calendar date value (`YYYY-MM-DD`).
//!
//! [`DateValue`] is a small `Copy` value type for the composite-component
//! domain. It validates the HTML-date-compatible year range `1..=9999`,
//! the month range, and the day range including leap years, and it only
//! accepts the canonical `YYYY-MM-DD` shape with ASCII digits.

use std::error::Error;
use std::fmt;

/// A validated calendar date.
///
/// The year uses the HTML `<input type="date">` compatible positive range
/// `1..=9999`. Month and day are validated against the Gregorian calendar,
/// including leap years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DateValue {
    year: u16,
    month: u8,
    day: u8,
}

/// Diagnostic error for [`DateValue`] construction and parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateError {
    /// Input does not match `YYYY-MM-DD` with ASCII digits and `-` separators.
    InvalidFormat,
    /// Year is outside `1..=9999`.
    InvalidYear,
    /// Month is outside `1..=12`.
    InvalidMonth,
    /// Day is outside `1..=days_in_month(year, month)`.
    InvalidDay,
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid date format: expected YYYY-MM-DD"),
            Self::InvalidYear => write!(f, "invalid date year: expected 1..=9999"),
            Self::InvalidMonth => write!(f, "invalid date month: expected 1..=12"),
            Self::InvalidDay => write!(f, "invalid date day for the given month"),
        }
    }
}

impl Error for DateError {}

/// Returns `true` for Gregorian leap years.
fn is_leap_year(year: u16) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Number of days in `month` for `year`. Returns `0` for an invalid month.
fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl DateValue {
    /// Creates a date after validating year, month, and day.
    ///
    /// # Errors
    ///
    /// Returns [`DateError::InvalidYear`] for year `0`,
    /// [`DateError::InvalidMonth`] for months outside `1..=12`, and
    /// [`DateError::InvalidDay`] for days outside the month (leap aware).
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DateError> {
        if year == 0 || year > 9999 {
            return Err(DateError::InvalidYear);
        }
        if !(1..=12).contains(&month) {
            return Err(DateError::InvalidMonth);
        }
        let max_day = days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(DateError::InvalidDay);
        }
        Ok(Self { year, month, day })
    }

    /// Parses a strict ISO date (`YYYY-MM-DD`).
    ///
    /// Only ASCII digits `0-9` and `-` separators at positions 4 and 7 are
    /// accepted. The input must be exactly 10 bytes; surrounding whitespace,
    /// other separators, non-ASCII digits, or trailing characters are
    /// rejected with [`DateError::InvalidFormat`]. Numeric but out-of-range
    /// fields map to [`DateError::InvalidYear`], [`DateError::InvalidMonth`],
    /// or [`DateError::InvalidDay`].
    ///
    /// # Errors
    ///
    /// See the format and range rules above.
    pub fn from_iso(value: &str) -> Result<Self, DateError> {
        let bytes = value.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(DateError::InvalidFormat);
        }
        for (index, byte) in bytes.iter().enumerate() {
            if index == 4 || index == 7 {
                continue;
            }
            if !byte.is_ascii_digit() {
                return Err(DateError::InvalidFormat);
            }
        }
        // ASCII digits only, so slicing at these boundaries is safe.
        let year: u16 = value[0..4].parse().map_err(|_| DateError::InvalidFormat)?;
        let month: u8 = value[5..7].parse().map_err(|_| DateError::InvalidFormat)?;
        let day: u8 = value[8..10].parse().map_err(|_| DateError::InvalidFormat)?;
        Self::new(year, month, day)
    }

    /// Alias for [`DateValue::from_iso`].
    ///
    /// # Errors
    ///
    /// Same as [`DateValue::from_iso`].
    pub fn parse(value: &str) -> Result<Self, DateError> {
        Self::from_iso(value)
    }

    /// Year in `1..=9999`.
    #[must_use]
    pub fn year(&self) -> u16 {
        self.year
    }

    /// Month in `1..=12`.
    #[must_use]
    pub fn month(&self) -> u8 {
        self.month
    }

    /// Day in `1..=days_in_month`.
    #[must_use]
    pub fn day(&self) -> u8 {
        self.day
    }

    /// Formats the canonical ISO date (`YYYY-MM-DD`, zero padded).
    #[must_use]
    pub fn to_iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_century_and_quadrennial_leap_days() {
        assert!(DateValue::new(2000, 2, 29).is_ok());
        assert!(DateValue::new(2024, 2, 29).is_ok());
        assert_eq!(DateValue::from_iso("2000-02-29").unwrap().day(), 29);
        assert_eq!(
            DateValue::from_iso("2024-02-29").unwrap().to_iso(),
            "2024-02-29"
        );
    }

    #[test]
    fn rejects_non_leap_century_feb_29() {
        assert_eq!(DateValue::new(1900, 2, 29), Err(DateError::InvalidDay));
        assert_eq!(
            DateValue::from_iso("1900-02-29"),
            Err(DateError::InvalidDay)
        );
        assert_eq!(
            DateValue::from_iso("2023-02-29"),
            Err(DateError::InvalidDay)
        );
    }

    #[test]
    fn validates_short_and_long_months() {
        assert!(DateValue::new(2024, 4, 30).is_ok());
        assert_eq!(DateValue::new(2024, 4, 31), Err(DateError::InvalidDay));
        assert!(DateValue::new(2024, 1, 31).is_ok());
        assert_eq!(DateValue::new(2024, 2, 28).is_ok(), true);
        assert_eq!(DateValue::new(2023, 2, 28).is_ok(), true);
        assert_eq!(DateValue::new(2024, 6, 31), Err(DateError::InvalidDay));
    }

    #[test]
    fn rejects_year_zero_and_out_of_range_fields() {
        assert_eq!(DateValue::new(0, 1, 1), Err(DateError::InvalidYear));
        assert_eq!(
            DateValue::from_iso("0000-01-01"),
            Err(DateError::InvalidYear)
        );
        assert_eq!(DateValue::new(2024, 0, 1), Err(DateError::InvalidMonth));
        assert_eq!(DateValue::new(2024, 13, 1), Err(DateError::InvalidMonth));
        assert_eq!(
            DateValue::from_iso("2024-00-10"),
            Err(DateError::InvalidMonth)
        );
        assert_eq!(DateValue::new(2024, 1, 0), Err(DateError::InvalidDay));
        assert_eq!(DateValue::new(2024, 1, 32), Err(DateError::InvalidDay));
    }

    #[test]
    fn round_trips_canonical_form() {
        for iso in ["0001-01-01", "1999-12-31", "2024-02-29", "9999-12-31"] {
            let value = DateValue::from_iso(iso).unwrap();
            assert_eq!(value.to_iso(), iso);
            assert_eq!(DateValue::parse(&value.to_iso()).unwrap(), value);
        }
        let built = DateValue::new(2024, 3, 5).unwrap();
        assert_eq!(built.to_iso(), "2024-03-05");
        assert_eq!(built.year(), 2024);
        assert_eq!(built.month(), 3);
        assert_eq!(built.day(), 5);
    }

    #[test]
    fn rejects_malformed_input() {
        for bad in [
            "",
            "2024-02-29 ",
            " 2024-02-29",
            "2024/02/29",
            "2024.02.29",
            "2024-2-29",
            "24-02-29",
            "2024-02-9",
            "2024-02-299",
            "2024-02-29T00:00",
            "abcd-ef-gh",
            "2024-13-01",
            "2024-00-10",
            // Full-width non-ASCII digits must not parse as numbers.
            "２０２４-02-29",
        ] {
            assert_eq!(
                DateValue::from_iso(bad),
                {
                    // Numeric-but-out-of-range months still surface as InvalidMonth.
                    if bad == "2024-13-01" {
                        Err(DateError::InvalidMonth)
                    } else if bad == "2024-00-10" {
                        Err(DateError::InvalidMonth)
                    } else {
                        Err(DateError::InvalidFormat)
                    }
                },
                "input: {bad:?}"
            );
        }
    }
}

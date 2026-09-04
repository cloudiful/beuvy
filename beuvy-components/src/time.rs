//! Strict 24-hour wall-clock time value.
//!
//! [`TimeValue`] accepts `HH:MM`, `HH:MM:SS`, and `HH:MM:SS.f[ff]`
//! (1-3 fractional digits, ASCII only; `.5` means 500 ms).
//!
//! Canonical output for [`TimeValue::to_iso`]: millisecond `!= 0` emits
//! `HH:MM:SS.mmm` (exactly three digits, so `.5` becomes `.500`);
//! else second `!= 0` emits `HH:MM:SS`; else emits `HH:MM`.
//! Hours are `0..=23`, minutes/seconds `0..=59`, milliseconds `0..=999`.
//! Longer fractions are rejected. No timezone or datetime composition.

use std::error::Error;
use std::fmt;

/// A validated 24-hour wall-clock time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimeValue {
    hour: u8,
    minute: u8,
    second: u8,
    millisecond: u16,
}

/// Diagnostic error for [`TimeValue`] construction and parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeError {
    /// Input does not match `HH:MM`, `HH:MM:SS`, or `HH:MM:SS.f[ff]`.
    InvalidFormat,
    /// Hour is outside `0..=23`.
    InvalidHour,
    /// Minute is outside `0..=59`.
    InvalidMinute,
    /// Second is outside `0..=59`.
    InvalidSecond,
    /// Fraction is empty, longer than 3 digits, or millisecond is `> 999`.
    InvalidFraction,
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidFormat => "invalid time format: expected HH:MM, HH:MM:SS, or HH:MM:SS.f",
            Self::InvalidHour => "invalid time hour: expected 0..=23",
            Self::InvalidMinute => "invalid time minute: expected 0..=59",
            Self::InvalidSecond => "invalid time second: expected 0..=59",
            Self::InvalidFraction => "invalid time fraction: expected 1-3 digits (0..=999 ms)",
        })
    }
}

impl Error for TimeError {}

/// Parses exactly two ASCII digits into `u8`.
fn parse_two_digits(value: &str) -> Result<u8, TimeError> {
    let bytes = value.as_bytes();
    if bytes.len() != 2 || !bytes.iter().all(|b| b.is_ascii_digit()) {
        return Err(TimeError::InvalidFormat);
    }
    value.parse().map_err(|_| TimeError::InvalidFormat)
}

impl TimeValue {
    /// Creates a time after validating each field.
    ///
    /// # Errors
    ///
    /// [`TimeError::InvalidHour`] for hours `> 23`,
    /// [`TimeError::InvalidMinute`] for minutes `> 59`,
    /// [`TimeError::InvalidSecond`] for seconds `> 59`, and
    /// [`TimeError::InvalidFraction`] for milliseconds `> 999`.
    pub fn new(hour: u8, minute: u8, second: u8, millisecond: u16) -> Result<Self, TimeError> {
        if hour > 23 {
            return Err(TimeError::InvalidHour);
        }
        if minute > 59 {
            return Err(TimeError::InvalidMinute);
        }
        if second > 59 {
            return Err(TimeError::InvalidSecond);
        }
        if millisecond > 999 {
            return Err(TimeError::InvalidFraction);
        }
        Ok(Self {
            hour,
            minute,
            second,
            millisecond,
        })
    }

    /// Parses `HH:MM`, `HH:MM:SS`, or `HH:MM:SS.f` (1-3 digits).
    ///
    /// Each of hour/minute/second is exactly two ASCII digits with `:`
    /// separators; the fraction follows one `.` (`.5` is 500 ms, `.12` is
    /// 120 ms). `HH:MM` must not carry a fraction. Wrong separators,
    /// non-ASCII digits, empty/long fractions, or trailing characters are
    /// rejected; out-of-range numerics map to the matching error variant.
    ///
    /// # Errors
    ///
    /// See the format and range rules above.
    pub fn from_iso(value: &str) -> Result<Self, TimeError> {
        if !value.is_ascii() {
            return Err(TimeError::InvalidFormat);
        }
        let (time_part, fraction) = match value.split_once('.') {
            Some((head, tail)) => (head, Some(tail)),
            None => (value, None),
        };
        // A `.` needs 1-3 digits; a second `.` fails this check too.
        if let Some(fraction) = fraction {
            let bad = fraction.is_empty()
                || fraction.len() > 3
                || !fraction.bytes().all(|b| b.is_ascii_digit());
            if bad {
                return Err(TimeError::InvalidFraction);
            }
        }

        let (hour, minute, second) = match time_part.len() {
            5 => {
                if time_part.as_bytes()[2] != b':' {
                    return Err(TimeError::InvalidFormat);
                }
                let hour = parse_two_digits(&time_part[0..2])?;
                let minute = parse_two_digits(&time_part[3..5])?;
                (hour, minute, 0)
            }
            8 => {
                let bytes = time_part.as_bytes();
                if bytes[2] != b':' || bytes[5] != b':' {
                    return Err(TimeError::InvalidFormat);
                }
                let hour = parse_two_digits(&time_part[0..2])?;
                let minute = parse_two_digits(&time_part[3..5])?;
                let second = parse_two_digits(&time_part[6..8])?;
                (hour, minute, second)
            }
            _ => return Err(TimeError::InvalidFormat),
        };

        // `HH:MM` must not carry a fraction.
        if time_part.len() == 5 && fraction.is_some() {
            return Err(TimeError::InvalidFormat);
        }

        let millisecond = match fraction {
            None => 0,
            Some(digits) => {
                let scale = match digits.len() {
                    1 => 100,
                    2 => 10,
                    3 => 1,
                    // Checked above; kept for exhaustiveness.
                    _ => return Err(TimeError::InvalidFraction),
                };
                let raw: u16 = digits.parse().map_err(|_| TimeError::InvalidFraction)?;
                raw * scale
            }
        };

        Self::new(hour, minute, second, millisecond)
    }

    /// Alias for [`TimeValue::from_iso`].
    ///
    /// # Errors
    ///
    /// Same as [`TimeValue::from_iso`].
    pub fn parse(value: &str) -> Result<Self, TimeError> {
        Self::from_iso(value)
    }

    /// Hour in `0..=23`.
    #[must_use]
    pub fn hour(&self) -> u8 {
        self.hour
    }

    /// Minute in `0..=59`.
    #[must_use]
    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// Second in `0..=59`.
    #[must_use]
    pub fn second(&self) -> u8 {
        self.second
    }

    /// Millisecond in `0..=999`.
    #[must_use]
    pub fn millisecond(&self) -> u16 {
        self.millisecond
    }

    /// Formats the canonical string (`HH:MM` / `HH:MM:SS` / `HH:MM:SS.mmm`).
    #[must_use]
    pub fn to_iso(&self) -> String {
        if self.millisecond != 0 {
            format!(
                "{:02}:{:02}:{:02}.{:03}",
                self.hour, self.minute, self.second, self.millisecond
            )
        } else if self.second != 0 {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
        } else {
            format!("{:02}:{:02}", self.hour, self.minute)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(value: TimeValue) -> (u8, u8, u8, u16) {
        (
            value.hour(),
            value.minute(),
            value.second(),
            value.millisecond(),
        )
    }

    fn check_iso(input: &str) -> TimeValue {
        TimeValue::from_iso(input).unwrap()
    }

    #[test]
    fn accepts_day_boundaries() {
        assert_eq!(parts(check_iso("00:00")), (0, 0, 0, 0));
        assert_eq!(check_iso("00:00").to_iso(), "00:00");
        assert_eq!(parts(check_iso("23:59:59.999")), (23, 59, 59, 999));
        assert_eq!(check_iso("23:59:59.999").to_iso(), "23:59:59.999");
        assert_eq!(TimeValue::new(0, 0, 0, 0).unwrap().to_iso(), "00:00");
        assert_eq!(
            TimeValue::new(23, 59, 59, 999).unwrap().to_iso(),
            "23:59:59.999"
        );
    }

    #[test]
    fn rejects_out_of_range_fields() {
        assert_eq!(TimeValue::new(24, 0, 0, 0), Err(TimeError::InvalidHour));
        assert_eq!(TimeValue::new(0, 60, 0, 0), Err(TimeError::InvalidMinute));
        assert_eq!(TimeValue::new(0, 0, 60, 0), Err(TimeError::InvalidSecond));
        assert_eq!(
            TimeValue::new(0, 0, 0, 1000),
            Err(TimeError::InvalidFraction)
        );
        assert_eq!(TimeValue::from_iso("24:00"), Err(TimeError::InvalidHour));
        assert_eq!(TimeValue::from_iso("12:60"), Err(TimeError::InvalidMinute));
        assert_eq!(
            TimeValue::from_iso("12:00:60"),
            Err(TimeError::InvalidSecond)
        );
    }

    #[test]
    fn validates_fraction_lengths_and_values() {
        for (input, expected) in [
            ("12:34:56.1", 100),
            ("12:34:56.12", 120),
            ("12:34:56.123", 123),
        ] {
            assert_eq!(check_iso(input).millisecond(), expected, "input: {input:?}");
        }
        assert_eq!(check_iso("12:34:56.000").millisecond(), 0);
        for bad in ["12:34:56.1234", "12:34:56.", "12:34:56.12345"] {
            assert_eq!(TimeValue::from_iso(bad), Err(TimeError::InvalidFraction));
        }
        // `HH:MM` must not carry a fraction.
        assert_eq!(
            TimeValue::from_iso("12:34.1"),
            Err(TimeError::InvalidFormat)
        );
    }

    #[test]
    fn canonical_output_is_stable() {
        // Fractions normalize to exactly three digits.
        for (input, expected) in [
            ("09:30:05.5", "09:30:05.500"),
            ("09:30:05.12", "09:30:05.120"),
        ] {
            assert_eq!(check_iso(input).to_iso(), expected);
        }
        assert_eq!(check_iso("09:30:05.123").to_iso(), "09:30:05.123");
        // Zero milliseconds drop the fraction; zero seconds drop to HH:MM.
        assert_eq!(check_iso("09:30:05.000").to_iso(), "09:30:05");
        assert_eq!(check_iso("09:30:05").to_iso(), "09:30:05");
        assert_eq!(check_iso("09:30").to_iso(), "09:30");
        assert_eq!(check_iso("09:30:00").to_iso(), "09:30");
        assert_eq!(TimeValue::new(0, 0, 0, 0).unwrap().to_iso(), "00:00");
        assert_eq!(TimeValue::new(0, 0, 5, 0).unwrap().to_iso(), "00:00:05");
    }

    #[test]
    fn round_trips_supported_shapes() {
        for iso in [
            "00:00",
            "09:30",
            "23:59",
            "09:30:05",
            "00:00:05",
            "09:30:05.500",
            "23:59:59.999",
        ] {
            let value = check_iso(iso);
            assert_eq!(value.to_iso(), iso, "input: {iso:?}");
            assert_eq!(TimeValue::parse(&value.to_iso()).unwrap(), value);
        }
        assert_eq!(parts(TimeValue::new(9, 5, 7, 20).unwrap()), (9, 5, 7, 20));
    }

    #[test]
    fn rejects_malformed_input() {
        for bad in [
            "",
            "9:30",
            "09:3",
            "09:30:5",
            "09-30",
            "09:30-05",
            "09:30:05,123",
            "09:30 ",
            " 09:30",
            "09:30:05.",
            "09:30:05.12a",
            "09:30:05..123",
            "12:34:56.1234",
            "12:34:56.123 ",
            "ab:cd",
            "ab:cd:ef",
            // Full-width non-ASCII digits must not parse as numbers.
            "０９:30",
        ] {
            assert!(TimeValue::from_iso(bad).is_err(), "input: {bad:?}");
        }
    }
}

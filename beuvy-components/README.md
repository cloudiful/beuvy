# beuvy-components

`beuvy-components` is the high-level composite components domain
foundation for Beuvy. It currently provides strict, dependency-free value
types shared by future composite components.

Dependency direction: `beuvy-runtime <- beuvy-components`. This crate does
not depend on `beuvy` (the declarative layer); if `beuvy` integrates these
components later, only `beuvy -> beuvy-components` is allowed.

## Current domain foundations

- `DateValue` (`date` module): strict calendar date. Accepts only
  `YYYY-MM-DD` with ASCII digits, year `1..=9999`, leap-aware day checks.
- `TimeValue` (`time` module): strict 24-hour wall-clock time. Accepts
  `HH:MM`, `HH:MM:SS`, and `HH:MM:SS.f[ff]` (1-3 fractional digits).
  Canonical output is `HH:MM`, `HH:MM:SS`, or `HH:MM:SS.mmm` with exactly
  three digits when milliseconds are non-zero. No timezone and no
  date/datetime composition.
- `CalendarMonth`/`Weekday`/`DateRange` (`calendar` module): Monday-first
  month navigation, fixed 6x7 `cells()` grid with `None` outside the month,
  and optional min/max date bounds with `contains`/`clamp`.
- `TimeRange`/`TimeStep` (`time_range` module): optional min/max time bounds
  with `contains`/`clamp`, and a midnight-aligned millisecond step
  (`1..=86_400_000`, default `60_000`) with saturating `next`/`previous`.

## Not yet implemented

The date picker / time picker / datetime picker composite UI and any Bevy
plugin/widget still live in a later phase and are not part of this crate
yet. This crate intentionally ships only domain contracts: value types plus
calendar/range/step foundations, with no Bevy plugin, no widget, and no
`beuvy-runtime` dependency.

## Usage

```rust
use beuvy_components::{DateValue, TimeValue};

let date = DateValue::from_iso("2024-02-29").unwrap();
assert_eq!(date.to_iso(), "2024-02-29");

let time = TimeValue::from_iso("09:30:05.5").unwrap();
assert_eq!(time.to_iso(), "09:30:05.500");
```

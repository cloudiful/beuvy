# beuvy-components

`beuvy-components` is the high-level composite components domain
foundation for Beuvy. It currently provides strict, dependency-free value
types shared by future composite components.

Dependency direction: `beuvy-runtime <- beuvy-components`. This crate does
not depend on `beuvy` (the declarative layer); if `beuvy` integrates these
components later, only `beuvy -> beuvy-components` is allowed.

## Current value types

- `DateValue` (`date` module): strict calendar date. Accepts only
  `YYYY-MM-DD` with ASCII digits, year `1..=9999`, leap-aware day checks.
- `TimeValue` (`time` module): strict 24-hour wall-clock time. Accepts
  `HH:MM`, `HH:MM:SS`, and `HH:MM:SS.f[ff]` (1-3 fractional digits).
  Canonical output is `HH:MM`, `HH:MM:SS`, or `HH:MM:SS.mmm` with exactly
  three digits when milliseconds are non-zero. No timezone and no
  date/datetime composition.

## Not yet implemented

The date picker / time picker / datetime picker composite UI lives in a
later phase and is not part of this crate yet. This foundation intentionally
ships no Bevy plugin, no widget, and no `beuvy-runtime` dependency.

## Usage

```rust
use beuvy_components::{DateValue, TimeValue};

let date = DateValue::from_iso("2024-02-29").unwrap();
assert_eq!(date.to_iso(), "2024-02-29");

let time = TimeValue::from_iso("09:30:05.5").unwrap();
assert_eq!(time.to_iso(), "09:30:05.500");
```

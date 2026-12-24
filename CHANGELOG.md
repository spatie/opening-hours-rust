# Changelog

All notable changes to `spatie-opening-hours` will be documented in this file.

## Unreleased

- Keep the next-day closing time when merging overlapping ranges that cross midnight.
- Return `InvalidTimeRange` when merged ranges end on the next day and last 24 hours or more, which a single range can't represent.

## 1.0.3 - 2026-12-01

- Return `&mut Self` from `set_timezone` and `set_output_timezone` to support chaining. Callers expecting `()` must terminate these calls with a semicolon.
- Borrow schedule data during queries and compare grouped hours without allocating formatted strings.
- Reject exception date ranges with unsupported separators instead of silently expanding them.
- Document chainable timezone setters and the upgrade from 1.0.2.

## 1.0.2 - 2026-11-30

- Update dependencies to their latest stable versions.

## 1.0.1 - 2026-11-24

- Focus the guides on schedules, errors, date/time values and iterators.

## 1.0.0 - 2026-11-24

- Initial Rust port of spatie/opening-hours: weekly schedules, exceptions, filters, overnight ranges, timezones, boundary searches, durations, structured data, and read-only value objects.

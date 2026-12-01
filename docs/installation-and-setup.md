---
title: Installation
weight: 3
---

Requires Rust 1.89 or newer. Install Rust using [rustup](https://rustup.rs/).

Add it to your application:

```sh
cargo add spatie-opening-hours
```

The date/time types, IANA timezone names, and JSON definition macro are re-exported as `chrono`, `chrono_tz`, and `serde_json`. No PHP runtime or external service is required.

## Upgrading from 1.0.2

In 1.0.3, `set_timezone` and `set_output_timezone` return `&mut OpeningHours` so you can chain them. This changes their return type from `()`. If a call is the final expression of a function or closure that returns `()`, add a semicolon:

```rust
use spatie_opening_hours::OpeningHours;

fn reset_timezone(opening_hours: &mut OpeningHours) {
    opening_hours.set_timezone(None);
}
# let mut opening_hours = OpeningHours::create(spatie_opening_hours::serde_json::json!({})).unwrap();
# reset_timezone(&mut opening_hours);
```

Exception date ranges accept `to` or a dash between dates. Replace unsupported separators such as `/` with one of these forms, for example `11-10 to 11-12`.

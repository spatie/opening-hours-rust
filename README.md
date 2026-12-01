# A helper to query and format a set of opening hours

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-opening-hours.svg?style=flat-square)](https://crates.io/crates/spatie-opening-hours)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/opening-hours-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/opening-hours-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/opening-hours-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-opening-hours.svg?style=flat-square)](https://crates.io/crates/spatie-opening-hours)

Describe a business' opening hours, add exceptions and check whether it is open on a given day or date.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use spatie_opening_hours::{OpeningHours, serde_json::json};

let opening_hours = OpeningHours::create(json!({
    "monday":    ["09:00-12:00", "13:00-18:00"],
    "tuesday":   ["09:00-12:00", "13:00-18:00"],
    "wednesday": ["09:00-12:00"],
    "thursday":  ["09:00-12:00", "13:00-18:00"],
    "friday":    ["09:00-12:00", "13:00-20:00"],
    "saturday":  ["09:00-12:00", "13:00-16:00"],
    "sunday":    [],
    "exceptions": {
        "2016-11-11": ["09:00-12:00"],
        "2016-12-25": [],
        "01-01": [],
        "12-25": ["09:00-12:00"]
    }
}))?;

assert!(opening_hours.is_open_on("monday")?);
assert!(opening_hours.is_closed_on("2016-12-25")?);
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/opening-hours-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/opening-hours-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/opening-hours-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-opening-hours
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Sebastian De Deyne](https://github.com/sebastiandedeyne)
- [Kyle Katarn](https://github.com/kylekatarnls)
- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/opening-hours-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/opening-hours-rust/blob/main/LICENSE.md).

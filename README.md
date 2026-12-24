<h1 align="center">tempora</h1>

<p align="center">
  <strong>Exact <a href="https://www.iso.org/iso-8601-date-and-time-format.html">ISO 8601</a> and <a href="https://www.w3.org/TR/xmlschema11-2/">XSD 1.1</a> durations for Rust.</strong><br>
  Nothing is rounded, and the crate is <code>no_std</code> and never allocates.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#getting-started">Getting Started</a> ·
  <a href="#features">Features</a> ·
  <a href="#scope">Scope</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/tempora"><img alt="crates.io" src="https://img.shields.io/crates/v/tempora"></a>
  <a href="https://docs.rs/tempora"><img alt="docs.rs" src="https://img.shields.io/docsrs/tempora"></a>
  <a href="#licence"><img alt="licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="msrv: 1.88" src="https://img.shields.io/badge/msrv-1.88-orange">
  <img alt="iso 8601-1" src="https://img.shields.io/badge/iso-8601--1-8a2be2">
  <img alt="xsd 1.1" src="https://img.shields.io/badge/xsd-1.1-8a2be2">
</p>

<p align="center">
  <a href="https://github.com/mskvarc/tempora/actions/workflows/tests.yaml"><img alt="tests" src="https://github.com/mskvarc/tempora/actions/workflows/tests.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/tempora/actions/workflows/clippy.yaml"><img alt="clippy" src="https://github.com/mskvarc/tempora/actions/workflows/clippy.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/tempora/actions/workflows/deny.yaml"><img alt="deny" src="https://github.com/mskvarc/tempora/actions/workflows/deny.yaml/badge.svg"></a>
</p>

---

## Overview

ISO 8601 writes a duration as `P3Y6M4DT12H30M5S`, and XSD 1.1 builds its `duration`, `dayTimeDuration` and `yearMonthDuration` datatypes on the same grammar. This crate reads both, keeps every number exact and writes the canonical text back. `P0.5Y` and `PT0.000000001S` parse without rounding, an XSD value holds whole months and exact seconds with XSD's order, and a syntax error gives the byte position and every token that could follow there.

Values are `Copy`, parsing borrows the text, errors hold no strings, and text is written through `Display`. Lengths as `core::time::Duration` come from a module named for the assumptions they need, since months and years have no fixed length.

## Getting Started

```toml
[dependencies]
tempora = "0.2.0"
```

Read durations of both standards, take a length, and see what a syntax error reports.

```rust
use core::time::Duration;
use tempora::{iso, utc_without_leap_seconds, xsd};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let duration: iso::Duration = "P1DT0,50S".parse()?;
    assert_eq!(duration.to_string(), "P1DT0.5S");
    assert_eq!(utc_without_leap_seconds::length(duration)?, Duration::new(86_400, 500_000_000));

    let value: xsd::Duration = "-P1DT24H".parse()?;
    assert_eq!(value.to_string(), "-P2D");
    assert_eq!("P1M".parse::<xsd::Duration>()?.partial_cmp(&"P30D".parse()?), None);

    let error = iso::Duration::parse_lexical("P1Y1W").unwrap_err();
    assert_eq!(
        error.to_string(),
        "not an ISO 8601 duration: expected a digit, a comma, a full stop or a designator (M or D) at position 4"
    );
    Ok(())
}
```

The [API reference](https://docs.rs/tempora) walks through each layer, the profile each value type reads and the bounds of every type.

## Features

With no features you get every layer. `serde` adds `Serialize` and `Deserialize` to every duration and to `Decimal`.

| Feature | Default | Enables |
|---|---|---|
| `serde` | no | Serialization of every duration as its canonical text and of `Decimal` in plain notation, without allocating |

## Scope

The crate reads the durations of ISO 8601-1 and the duration datatypes of XSD 1.1 Part 2, and follows the text of both standards. It does no calendar arithmetic, since adding a duration to a date needs an instant to anchor on, and that belongs in a date and time library. It does not read the extensions of ISO 8601-2, the alternative format, time intervals or recurring time intervals. XSD's whitespace processing is left to the caller, who collapses a schema value's whitespace before reading it.

## Documentation

The API reference is on [docs.rs](https://docs.rs/tempora). The [contributing guide](CONTRIBUTING.md) covers the setup, the checks a pull request passes and the benchmarks.

## Community

Report bugs and suggest features in [issues](https://github.com/mskvarc/tempora/issues), and ask questions in [discussions](https://github.com/mskvarc/tempora/discussions). Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE.md) or the [MIT licence](LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

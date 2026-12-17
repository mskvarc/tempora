# tempora

[![Crate](https://img.shields.io/crates/v/tempora.svg?style=flat-square)](https://crates.io/crates/tempora)
[![Docs](https://img.shields.io/docsrs/tempora?style=flat-square)](https://docs.rs/tempora)
[![MSRV](https://img.shields.io/crates/msrv/tempora?style=flat-square)](https://crates.io/crates/tempora)
[![Licence](https://img.shields.io/crates/l/tempora.svg?style=flat-square)](#licence)

ISO 8601 and XSD duration types with exact decimal components. `P3Y6M4DT12H30M5S`, `P0.5Y` and `PT0.000000001S` parse into an `iso::Duration` without rounding. The XSD 1.1 `duration`, `dayTimeDuration` and `yearMonthDuration` hold whole months and exact seconds. A syntax error gives the byte position and what could follow there. Lengths as `core::time::Duration` come from the `utc_without_leap_seconds` module, since months and years have no fixed length.

The crate is `no_std` and does not allocate. Values are `Copy`, parsing borrows the text, errors hold no strings, and text is written through `Display`.

## Install

```sh
cargo add tempora
```

## Layers

- [`lexical`](https://docs.rs/tempora/latest/tempora/lexical/) holds a duration as written. It borrows the text and keeps each number as digits, with no bound.
- [`iso`](https://docs.rs/tempora/latest/tempora/iso/) reads the ISO 8601-1 format with designators. Its value `iso::Duration` has one exact `Decimal` per time scale unit.
- [`xsd`](https://docs.rs/tempora/latest/tempora/xsd/) reads the XSD 1.1 `duration`, `dayTimeDuration` and `yearMonthDuration`. Their values have whole months and exact seconds with one sign, and XSD's canonical form and order.
- [`utc_without_leap_seconds`](https://docs.rs/tempora/latest/tempora/utc_without_leap_seconds/) gives lengths as `core::time::Duration`, with a minute of 60 seconds and a day of 86,400.

### Lexical forms

A syntax error gives the byte offset of the first character no duration continues with, and every token a duration could continue with there.

```rust
use tempora::{
    Unit,
    iso::Duration,
    lexical::{SyntaxError, Token},
};

fn main() -> Result<(), SyntaxError> {
    let lexical = Duration::parse_lexical("P3Y6M4DT12H30M5S")?;
    let minutes = lexical.element(Unit::Minutes).map(|element| element.number().as_str());
    assert_eq!(minutes, Some("30"));

    let error = Duration::parse_lexical("P1Y1W").unwrap_err();
    assert_eq!(error.position(), 4);
    assert!(!error.expected().contains(Token::Designator(Unit::Weeks)));
    assert_eq!(
        error.to_string(),
        "not an ISO 8601 duration: expected a digit, a comma, a full stop or a designator (M or D) at position 4"
    );
    Ok(())
}
```

### ISO 8601 values

An `iso::Duration` is its components. ISO 8601 gives no unit a fixed length. A calendar month lasts 28 to 31 days, and a calendar day lasts 24 hours unless a leap second or a change of local time alters it. Values therefore keep their units, compare component by component and have no order. The canonical form only changes the spelling. Two regroupings hold everywhere in the calendar, and each is an explicit method. `with_years_as_months` counts 12 months a year, and `with_weeks_as_days` counts 7 days a week.

```rust
use tempora::iso::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let duration: Duration = "P01DT0,50S".parse()?;
    assert_eq!(duration.to_string(), "P1DT0.5S");
    assert_ne!("P1D".parse::<Duration>()?, "PT24H".parse::<Duration>()?);
    assert_eq!("P2W".parse::<Duration>()?.with_weeks_as_days()?.to_string(), "P14D");
    Ok(())
}
```

### XSD 1.1 values

An XSD value has whole months and exact seconds, which share one sign. A year adds 12 months and a day adds 86,400 seconds, so `P1D` equals `PT24H`, but `P1M` does not equal `P30D`. `xsd::Duration` has XSD's partial order, which compares the instants reached from four reference dates, so `P1M` and `P30D` are incomparable. `DayTimeDuration` and `YearMonthDuration` are totally ordered. Values convert between `iso` and `xsd` where the target can hold them.

```rust
use tempora::{iso, xsd::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let duration: Duration = "-P1DT24H".parse()?;
    assert_eq!(duration.to_string(), "-P2D");
    assert!(duration < "PT0S".parse()?);
    assert_eq!("P1M".parse::<Duration>()?.partial_cmp(&"P30D".parse()?), None);
    assert_eq!(Duration::try_from("P2W".parse::<iso::Duration>()?)?.to_string(), "P14D");
    Ok(())
}
```

### Lengths

A length needs assumptions that ISO 8601 does not make, so it comes from a module named for them. `utc_without_leap_seconds::length` gives a `core::time::Duration` with a minute of 60 seconds and a day of 86,400, as POSIX time counts them. Years and months have no length under it.

The other way needs no model. A `core::time::Duration` converts into the seconds of an `iso::Duration` (`PT90.5S`), an `xsd::Duration` or a `DayTimeDuration`. An XSD value with no months converts back when it is not negative and a `core::time::Duration` holds its seconds.

```rust
use core::time::Duration;
use tempora::{
    iso,
    utc_without_leap_seconds::{self, LengthError},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let duration: iso::Duration = "P1.5D".parse()?;
    assert_eq!(utc_without_leap_seconds::length(duration)?, Duration::from_secs(129_600));

    let tenth_of_a_year: iso::Duration = "P0.1Y".parse()?;
    assert_eq!(utc_without_leap_seconds::length(tenth_of_a_year), Err(LengthError::CalendarMonths));
    Ok(())
}
```

## Profiles

Each value type reads its profile with `parse_lexical`, and converts only from a lexical form its own profile read.

- `iso::Duration::parse_lexical` reads ISO 8601-1 clause 5.5.2, the format with designators. It takes no sign, and weeks stand alone. Only the last element may carry a fraction, after a comma or a full stop, with a digit on each side.
- `xsd::Duration::parse_lexical` reads the XSD 1.1 Part 2 `duration`. It takes an optional minus sign and no weeks. Only seconds may carry a fraction, after a full stop, with a digit on at least one side.
- `xsd::DayTimeDuration::parse_lexical` reads `dayTimeDuration`, the `duration` forms with only days and a time part.
- `xsd::YearMonthDuration::parse_lexical` reads `yearMonthDuration`, the `duration` forms with only years and months.

Every profile takes uppercase designators only, and none reads the alternative format (`P0003-06-04T12:30:05`).

```rust
use tempora::{iso, xsd};

assert!(iso::Duration::parse_lexical("PT0,5S").is_ok());
assert!(iso::Duration::parse_lexical("P1DT2.5H").is_ok());
assert!(iso::Duration::parse_lexical("P1.5DT2H").is_err());
assert!(iso::Duration::parse_lexical("-P1D").is_err());
assert!(iso::Duration::parse_lexical("P1W2D").is_err());

assert!(xsd::Duration::parse_lexical("-P1D").is_ok());
assert!(xsd::Duration::parse_lexical("PT5.S").is_ok());
assert!(xsd::Duration::parse_lexical("PT0,5S").is_err());
assert!(xsd::Duration::parse_lexical("P1W").is_err());
```

## Bounds

A number that does not fit its type is an error.

- `Decimal` is the number of every `iso` component and of XSD seconds. It holds up to 38 fractional digits, and its digits, read as one integer without trailing fractional zeros, fit in a `u128`.
- XSD months go up to `u32::MAX`.
- `utc_without_leap_seconds::length` refuses a fraction finer than a nanosecond and a length past `core::time::Duration::MAX`.

## What tempora does not do

- Calendar arithmetic. Adding a duration to a date or a time needs an instant to anchor on, and belongs in a date and time library.
- The extensions of ISO 8601-2, such as negative durations, weeks beside other units and a fraction on any component.
- The alternative format, time intervals and recurring time intervals.
- XSD's whitespace processing. The caller collapses a schema value's whitespace (XSD 1.1 Part 2 3.3.6.3) before reading it.

## Feature flags

- `serde`, off by default. Every duration serializes as its canonical text and deserializes from any lexical form its `FromStr` reads. A `Decimal` serializes and deserializes in plain notation. Neither allocates, whatever the serializer. A refused string reports the typed error's message.

```rust
# #[cfg(feature = "serde")]
use tempora::xsd::Duration;

# #[cfg(feature = "serde")]
fn main() -> Result<(), serde_json::Error> {
    let duration: Duration = serde_json::from_str(r#""-P1DT24H""#)?;
    assert_eq!(serde_json::to_string(&duration)?, r#""-P2D""#);

    let error = serde_json::from_str::<Duration>(r#""P1W""#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "not an xsd:duration: expected a digit or a designator (Y, M or D) at position 2 at line 1 column 5"
    );
    Ok(())
}
# #[cfg(not(feature = "serde"))]
# fn main() {}
```

## Benchmarks

```sh
cargo bench --bench parse
cargo bench --bench parse -- --warm-up-time 1 --measurement-time 3 --noplot
```

The second command is a shorter run without plots. Criterion draws plots only when gnuplot is installed. Both compare tempora with `xsd-rs` 0.11.0 on XSD lexical forms, values and canonical text, and with jiff 1.1.1's `SpanParser` on ISO 8601 durations. They also time the orders of `duration` and `dayTimeDuration` values and the canonical text of ISO 8601 durations.

## MSRV

Rust 1.88 (edition 2024).

## Community

Report bugs and suggest features in [issues](https://github.com/mskvarc/tempora/issues), and ask questions in [discussions](https://github.com/mskvarc/tempora/discussions). Everyone taking part follows the [Code of Conduct](https://github.com/mskvarc/tempora/blob/main/CODE_OF_CONDUCT.md). The [contributing guide](https://github.com/mskvarc/tempora/blob/main/CONTRIBUTING.md) covers the setup and the checks a pull request passes.

## Licence

Licensed under either of

- [Apache-2.0](https://github.com/mskvarc/tempora/blob/main/LICENSE-APACHE.md)
- [MIT](https://github.com/mskvarc/tempora/blob/main/LICENSE-MIT.md)

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

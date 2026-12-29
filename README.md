# `tempora`

`tempora` reads, compares, converts and writes durations such as `P3Y6M4DT12H30M5S`, as ISO 8601 and XML Schema (XSD) 1.1 define them. It never rounds a number. `P0.5Y` stays half a year, and `PT0.0000000001S` keeps all of its digits.

It works without the standard library or an allocator, and by default it depends only on `itoa`. If a text isn't a duration, the error has the position and says what could stand there.

<!-- badges: no-alloc iso/8601-1=https://www.iso.org/standard/70907.html xsd/1.1=https://www.w3.org/TR/xmlschema11-2/ -->

<p>
  <a href="https://crates.io/crates/tempora"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/tempora?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/tempora"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/tempora?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/tempora?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std, no alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std%2C+no+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/tempora/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/tempora/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://www.iso.org/standard/70907.html"><img alt="implements iso 8601-1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=iso&amp;message=8601-1&amp;color=6f42c1"></a>
  <a href="https://www.w3.org/TR/xmlschema11-2/"><img alt="implements xsd 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=xsd&amp;message=1.1&amp;color=6f42c1"></a>
</p>

**Use** &nbsp;[Getting&nbsp;started](#getting-started) · [Pick&nbsp;a&nbsp;type](#pick-a-type) · [Errors](#find-out-what-is-wrong) · [Read&nbsp;and&nbsp;build](#read-and-build) · [Seconds](#get-the-length-in-seconds) · [Compare](#compare) · [Convert](#convert-between-iso-8601-and-xsd) · [Serde](#use-it-with-serde) · [Examples](#complete-examples)<br>
**Details** &nbsp;[Why&nbsp;`tempora`](#why-tempora) · [Where&nbsp;it&nbsp;fits](#where-it-fits) · [Comparison](#comparison) · [Standards](#standards) · [Features](#features) · [Stability](#stability) · [Correctness](#correctness)<br>
**Project** &nbsp;[Upgrading](#upgrading-from-01) · [Community](#community) · [Licence](#licence)

## Getting started

```bash
cargo add tempora
```

Parse a text into the duration type of its standard. Here that is ISO 8601.

```rust
use core::time::Duration;

use tempora::{iso, utc_without_leap_seconds};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ISO 8601 allows a comma or a full stop.
    let timeout: iso::Duration = "PT1M30,5S".parse()?;
    assert_eq!(timeout.to_string(), "PT1M30.5S");

    let length = utc_without_leap_seconds::length(timeout)?;
    assert_eq!(length, Duration::from_millis(90_500));

    let error = "P1DT".parse::<iso::Duration>().unwrap_err();
    assert_eq!(
        error.to_string(),
        "not an ISO 8601 duration: expected a digit at position 4"
    );
    Ok(())
}
```

The full API is on [docs.rs](https://docs.rs/tempora). There are also [complete examples](#complete-examples) for tasks that need more than one call.

## Why `tempora`

Parsers differ in which durations they accept, and in how exactly they keep the numbers. [`iso8601-duration`](https://crates.io/crates/iso8601-duration) 0.2.0 holds each number as an `f32`, so it reads `PT16777217S` as 16,777,216 seconds. It also refuses the comma in `PT0,5S`, which ISO 8601 allows. The `Span` of [`jiff`](https://crates.io/crates/jiff) 1.1.1 is made for calculating with dates. It takes a fraction only on hours, minutes and seconds, as its documentation says, so it refuses `P0.5Y`.

`tempora` accepts what the standards allow and nothing else, and it keeps every digit. It has the durations of both ISO 8601 and XSD, and converts between them.

[`xsd-rs`](https://crates.io/crates/xsd-rs), [`ngsi-ld`](https://crates.io/crates/ngsi-ld) and [Andromeda](https://andromeda.skvarc.com), an open-source context broker, use `tempora`. They have the same maintainer.

## Usage

### Pick a type

There is one type for ISO 8601, and one for each of the three duration datatypes of XSD.

| Type | Examples |
|---|---|
| `iso::Duration` | `P1Y2M`, `P2W`, `PT0,5S` |
| `xsd::Duration` | `-P1DT0.5S`, `P1Y2M` |
| `xsd::DayTimeDuration` | `-P1DT0.5S`, `P2D` |
| `xsd::YearMonthDuration` | `-P1Y2M`, `P14M` |

ISO 8601 has weeks, and allows a fraction on the last number. XSD has a minus sign, and allows a fraction only on the seconds. Each type accepts only what its standard allows. In a few places the standards aren't clear, and the [details](docs/standards.md) say what `tempora` does there.

### Find out what is wrong

`parse_lexical` checks a text without calculating its value. Its error has the position in bytes and the set of characters that could stand there. With `parse`, you find the same error in `ParseError::Syntax`.

```rust
use tempora::{Unit, iso, lexical::Token};

fn main() {
    let error = iso::Duration::parse_lexical("P1Y1W").unwrap_err();
    assert_eq!(error.position(), 4);
    assert!(error.expected().contains(Token::Designator(Unit::Days)));
    assert_eq!(
        error.expected().to_string(),
        "a digit, a comma, a full stop or a designator (M or D)"
    );
}
```

If the text is valid, you get a `Lexical`. It borrows the text and gives you each number as it was written, with its leading zeros. It has no limit on the number of digits. To calculate the value, pass it to `iso::Duration::try_from`.

### Read and build

An `iso::Duration` has one number for each unit. The number is a `Decimal`, which has up to 38 digits after the full stop. A number that doesn't fit is an error.

An `xsd::Duration` has a sign, a whole number of months, and the seconds as a `Decimal`. A year counts as 12 months, and a day as 24 hours.

```rust
use tempora::{Decimal, Sign, Unit, iso, xsd};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let duration: iso::Duration = "P1Y2.25M".parse()?;
    let months = duration.get(Unit::Months);
    assert_eq!(months.integer_part(), 2);
    assert_eq!((months.mantissa(), months.scale()), (225, 2));

    let built = iso::Duration::builder()
        .hours(Decimal::from_integer(1))
        .minutes(Decimal::new(305, 1)?)
        .build()?;
    assert_eq!(built.to_string(), "PT1H30.5M");

    let negative: xsd::Duration = "-P1Y2MT1M".parse()?;
    assert_eq!((negative.sign(), negative.months()), (Sign::Negative, 14));
    assert_eq!(negative.seconds(), Decimal::from_integer(60));
    Ok(())
}
```

`build` returns an error for what ISO 8601 doesn't allow, such as weeks together with days. To build an XSD duration, pass the sign, the months and the seconds to `xsd::Duration::new`.

### Get the length in seconds

In ISO 8601, a minute has 60 seconds and a day has 24 hours, except when there is a leap second or the clocks change. `utc_without_leap_seconds::length` ignores these exceptions, as Unix time does. For years and months it returns an error, because their length depends on the date. It also returns one for anything finer than a nanosecond, so it never cuts off a digit.

For an `xsd::Duration` or a `DayTimeDuration`, use `core::time::Duration::try_from`. It follows the same rules, and also returns an error if the duration is negative.

```rust
use core::time::Duration;

use tempora::{
    iso,
    utc_without_leap_seconds::{LengthError, length},
    xsd,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(length("P1.5D".parse()?), Ok(Duration::from_secs(129_600)));
    assert_eq!(length("P1M".parse()?), Err(LengthError::CalendarMonths));

    // The other way round, only XSD splits them into hours and minutes.
    let seconds = Duration::from_secs(5_400);
    assert_eq!(iso::Duration::from(seconds).to_string(), "PT5400S");
    let duration = xsd::Duration::from(seconds);
    assert_eq!(duration.to_string(), "PT1H30M");
    assert_eq!(Duration::try_from(duration), Ok(seconds));
    Ok(())
}
```

### Compare

In XSD, a day has 24 hours and a year has 12 months, so `P1D` equals `PT24H` and `P1Y` equals `P12M`. An `iso::Duration` compares each unit on its own, so `P1D` and `PT24H` are different there. To treat them as equal, [convert both to XSD](#convert-between-iso-8601-and-xsd) first. An `iso::Duration` also has no `<` or `>`.

A month can be shorter or longer than 30 days, so `P1M` and `P30D` can't be compared. For them, `partial_cmp` returns `None`, and `<` and `>` are both false.

```rust
use core::cmp::Ordering;

use tempora::{iso, xsd};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_ne!("P1D".parse::<iso::Duration>()?, "PT24H".parse()?);
    assert_eq!("P1D".parse::<xsd::Duration>()?, "PT24H".parse()?);

    let month: xsd::Duration = "P1M".parse()?;
    assert_eq!(month.partial_cmp(&"P30D".parse()?), None);
    assert_eq!(month.partial_cmp(&"P32D".parse()?), Some(Ordering::Less));
    Ok(())
}
```

Two `DayTimeDuration` values can always be compared, and so can two `YearMonthDuration` values, so you can sort them.

### Convert between ISO 8601 and XSD

Use `try_from` in both directions. It fails if the other type can't hold the value, such as a negative duration in ISO 8601 or half a month in XSD.

```rust
use tempora::{iso, xsd};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let weeks: iso::Duration = "P2W".parse()?;
    assert_eq!(xsd::Duration::try_from(weeks)?.to_string(), "P14D");

    let half_a_month: iso::Duration = "P0.5M".parse()?;
    assert!(xsd::Duration::try_from(half_a_month).is_err());

    let negative: xsd::Duration = "-P1D".parse()?;
    assert!(iso::Duration::try_from(negative).is_err());
    Ok(())
}
```

### Use it with Serde

With the `serde` feature, every duration is a string in JSON and other formats. If the text isn't valid, Serde's error contains the message of `parse`.

```rust
use tempora::xsd;

fn main() -> Result<(), serde_json::Error> {
    let duration: xsd::Duration = serde_json::from_str(r#""-P1DT24H""#)?;
    assert_eq!(serde_json::to_string(&duration)?, r#""-P2D""#);
    Ok(())
}
```

### Complete examples

Each of these programs answers one question and points out a mistake that is easy to make. In a clone of the repository, `cargo run --all-features --example timeout` runs the first one.

- [Use a duration from a configuration file as a timeout](examples/timeout.rs)
- [Show someone what is wrong with the duration they typed](examples/explain_error.rs)
- [Add a duration to a date](examples/add_to_date.rs)
- [Check that a duration isn't longer than a limit](examples/check_limit.rs)
- [Write a `core::time::Duration` as text](examples/write_length.rs)
- [Read durations from JSON](examples/read_json.rs)
- [Read a duration from an XML document](examples/read_xml.rs)
- [Store a duration as microseconds](examples/to_microseconds.rs)

## Where it fits

`tempora` is a good fit in these cases.

- You read durations that other programs wrote, and have to keep or pass on the exact value.
- You have to refuse everything that isn't in ISO 8601-1 or XSD. `jiff`, for example, also accepts `p1d` and `P1W2D`, as the Temporal API of JavaScript does.
- You read both ISO 8601 and XSD durations, and convert between them.
- You tell people what is wrong with the duration that they typed.

Something else is a better fit in these.

- You add durations to each other or to a date, or need the time between two dates. `tempora` doesn't do any of this. Use [`jiff`](https://crates.io/crates/jiff), which also knows time zones. The two [work together](examples/add_to_date.rs).
- You want people to write `2h 30m` in a configuration file. Use [`humantime`](https://crates.io/crates/humantime) or `jiff`.
- You read intervals such as `2026-01-01/P1M`, or durations such as `-P1W2D` from part 2 of ISO 8601. `tempora` refuses both, and `jiff` reads the second one.
- You need the other datatypes of XSD, such as `dateTime`. Use [`xsd-rs`](https://crates.io/crates/xsd-rs), which I also write.

## Comparison

This is what each crate makes of the same text. The versions are `jiff` 1.1.1 with its `Span`, `iso8601-duration` 0.2.0 and [`speedate`](https://crates.io/crates/speedate) 0.19.0.

| Text | `tempora` | `jiff` | `iso8601-duration` | `speedate` |
|---|---|---|---|---|
| `PT0.1234567891S` | exact | refused | 0.12345679&nbsp;s | 0.123457&nbsp;s |
| `P20000Y` | 20,000 years | refused | 20,000 years | 7,300,000 days |
| `P1M` | 1 month | 1 month | 1 month | 30 days |
| `P0.5Y` | 0.5 years | refused | 0.5 years | 182.5 days |
| `PT0,5S` | 0.5&nbsp;s | 0.5&nbsp;s | refused | 0.5&nbsp;s |
| `P1DT` | refused | refused | 1 day | 1 day |
| `P1.5DT2H` | refused | refused | 1.5 days, 2&nbsp;h | refused |
| `P1W2D` | refused | 1 week, 2 days | refused | 9 days |
| `p1d` | refused | 1 day | refused | refused |

ISO 8601-1 allows the first five texts, and it doesn't allow the last three. Part 2 of the standard also allows `P1.5DT2H` and `P1W2D`. Part 1 has no clear rule for `P1DT`, which `tempora` refuses, [as XSD does](docs/standards.md#iso-8601).

A `Span` holds at most 19,998 years and nothing finer than a nanosecond, so `jiff` refuses the first two texts. `speedate` is made for reading dates and times too. It stores a duration as days, seconds and microseconds, and counts a year as 365 days and a month as 30. Both crates also read negative durations. In `tempora`, use an XSD type for those.

## Standards

| Standard | What `tempora` covers |
|---|---|
| [ISO&nbsp;8601-1:2019](https://www.iso.org/standard/70907.html) | Durations with designators, such as `P1DT12H` and `P2W` |
| [XSD&nbsp;1.1&nbsp;Part&nbsp;2](https://www.w3.org/TR/xmlschema11-2/) | `duration`, `dayTimeDuration` and `yearMonthDuration`, with their order and canonical text |

The modules are `iso` and `xsd`. `tempora` doesn't read time intervals, the alternative format `P0003-06-04T12:30:05`, or the extensions in part 2 of ISO 8601.

Parsers differ on unusual input. The [details for each standard](docs/standards.md) show what `tempora` does with it, and which section decides it.

## Features

| Feature | What it adds |
|---|---|
| `serde` | `Serialize` and `Deserialize` for the durations and for `Decimal` |

No feature is on by default. `tempora` never needs `std` or an allocator, and this is also true with `serde`. Without an allocator, use `write!` in place of `to_string`.

## Stability

`tempora` follows [Semantic Versioning](https://semver.org). Before 1.0, a breaking change comes only in a new 0.x version, and the changelog names it. I plan a 1.0 once the API has settled.

It needs Rust 1.88.0 or later. I only raise that in a new 0.x version and never in a patch release.

## Correctness

- Each of the four types is checked against a regular expression for its format, with more than 100,000 different texts per type. For XSD these are the expressions that the standard prints, with one misprint corrected.
- The values and the canonical texts of XSD are compared with a second implementation of the formulas in the standard.
- The order of XSD durations is compared with the dates that `jiff` calculates, for about 400,000 different pairs.
- The tests write values as text, read them back and get the same values.
- The crate forbids `unsafe` code. Its lints also refuse `panic!` and `unwrap`, and the tests read 100,000 random texts without a panic.

## Upgrading from 0.1

`PT.5S` and `PT5.S` are errors in the XSD types since 0.2.0, and 0.1.0 accepted them. The compiler can't tell you about this one, so check the texts that you read. The [notes on version 0.2.0](CHANGELOG.md#020---2026-12-25) list the other changes.

## Community

- Ask questions in [discussions](https://github.com/mskvarc/tempora/discussions).
- Report bugs and suggest features in [issues](https://github.com/mskvarc/tempora/issues). If `tempora` disagrees with a standard, that belongs there too.
- [Contributing](CONTRIBUTING.md) covers the setup and the checks that a pull request has to pass.
- Please report security problems privately, as the [security policy](SECURITY.md) explains.

Everyone here follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE.md) or the [MIT licence](LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

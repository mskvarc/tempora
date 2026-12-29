//! ISO 8601 and XSD 1.1 durations with exact decimal components.
//!
//! `P3Y6M4DT12H30M5S`, `P0.5Y` and `PT0.000000001S` parse into an [`iso::Duration`] without rounding. The XSD 1.1
//! `duration`, `dayTimeDuration` and `yearMonthDuration` hold whole months and exact seconds. A syntax error gives the
//! byte position and what could follow there. Lengths as [`core::time::Duration`] come from the
//! [`utc_without_leap_seconds`] module, since months and years have no fixed length.
//!
//! The crate is `no_std` and does not allocate. Values are `Copy`, parsing borrows the text, errors hold no strings,
//! and text is written through `Display`.
//!
//! # Layers
//!
//! - [`lexical`] holds a duration as written. It borrows the text and keeps each number as digits, with no bound.
//! - [`iso`] reads the ISO 8601-1 format with designators. Its value [`iso::Duration`] has one exact [`Decimal`] per
//!   time scale unit.
//! - [`xsd`] reads the XSD 1.1 `duration`, `dayTimeDuration` and `yearMonthDuration`. Their values have whole months
//!   and exact seconds with one sign, and XSD's canonical form and order.
//! - [`utc_without_leap_seconds`] gives lengths as [`core::time::Duration`], with a minute of 60 seconds and a day of
//!   86,400.
//!
//! ## Lexical forms
//!
//! A syntax error gives the byte offset of the first character no duration continues with, and every token a duration
//! could continue with there.
//!
//! ```
//! use tempora::{Unit, iso::Duration, lexical::Token};
//!
//! let lexical = Duration::parse_lexical("P3Y6M4DT12H30M5S")?;
//! let minutes = lexical.element(Unit::Minutes).map(|element| element.number().as_str());
//! assert_eq!(minutes, Some("30"));
//!
//! let error = Duration::parse_lexical("P1Y1W").unwrap_err();
//! assert_eq!(error.position(), 4);
//! assert!(!error.expected().contains(Token::Designator(Unit::Weeks)));
//! assert_eq!(
//!     error.to_string(),
//!     "not an ISO 8601 duration: expected a digit, a comma, a full stop or a designator (M or D) at position 4"
//! );
//! # Ok::<(), tempora::lexical::SyntaxError>(())
//! ```
//!
//! ## ISO 8601 values
//!
//! An [`iso::Duration`] is its components. ISO 8601 gives no unit above the second a fixed length. A calendar month
//! lasts 28 to 31 days, and a calendar day lasts 24 hours unless a leap second or a change of local time alters it.
//! Values therefore keep their units, compare component by component and have no order. The canonical form only changes
//! the spelling. Two regroupings hold everywhere in the calendar, and each is an explicit method.
//! [`with_years_as_months`](iso::Duration::with_years_as_months) counts 12 months a year, and
//! [`with_weeks_as_days`](iso::Duration::with_weeks_as_days) counts 7 days a week.
//!
//! ```
//! use tempora::iso::Duration;
//!
//! let duration: Duration = "P01DT0,50S".parse()?;
//! assert_eq!(duration.to_string(), "P1DT0.5S");
//! assert_ne!("P1D".parse::<Duration>()?, "PT24H".parse::<Duration>()?);
//! assert_eq!(
//!     "P2W".parse::<Duration>()?.with_weeks_as_days()?.to_string(),
//!     "P14D"
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## XSD 1.1 values
//!
//! An XSD value has whole months and exact seconds, which share one sign. A year adds 12 months and a day adds 86,400
//! seconds, so `P1D` equals `PT24H`, but `P1M` does not equal `P30D`. [`xsd::Duration`] has XSD's partial order, which
//! compares the instants reached from four reference dates, so `P1M` and `P30D` are incomparable. So are `P400Y` and
//! `P146097D`, which reach the same instants without being equal.
//! [`DayTimeDuration`](xsd::DayTimeDuration) and [`YearMonthDuration`](xsd::YearMonthDuration) are totally ordered.
//! Values convert between [`iso`] and [`xsd`] where the target can hold them.
//!
//! ```
//! use tempora::{iso, xsd::Duration};
//!
//! let duration: Duration = "-P1DT24H".parse()?;
//! assert_eq!(duration.to_string(), "-P2D");
//! assert!(duration < "PT0S".parse()?);
//! assert_eq!(
//!     "P1M".parse::<Duration>()?.partial_cmp(&"P30D".parse()?),
//!     None
//! );
//! assert_eq!(
//!     Duration::try_from("P2W".parse::<iso::Duration>()?)?.to_string(),
//!     "P14D"
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Lengths
//!
//! A length needs assumptions that ISO 8601 does not make, so it comes from a module named for them.
//! [`utc_without_leap_seconds::length`] gives a [`core::time::Duration`] with a minute of 60 seconds and a day of
//! 86,400, as POSIX time counts them. Years and months have no length under it.
//!
//! The other way needs no model. A [`core::time::Duration`] converts into the seconds of an [`iso::Duration`]
//! (`PT90.5S`), an [`xsd::Duration`] or a [`DayTimeDuration`](xsd::DayTimeDuration). An XSD value with no months
//! converts back when it is not negative and a [`core::time::Duration`] holds its seconds.
//!
//! ```
//! use core::time::Duration;
//! use tempora::{
//!     iso,
//!     utc_without_leap_seconds::{self, LengthError},
//! };
//!
//! let duration: iso::Duration = "P1.5D".parse()?;
//! assert_eq!(
//!     utc_without_leap_seconds::length(duration)?,
//!     Duration::from_secs(129_600)
//! );
//!
//! let tenth_of_a_year: iso::Duration = "P0.1Y".parse()?;
//! assert_eq!(
//!     utc_without_leap_seconds::length(tenth_of_a_year),
//!     Err(LengthError::CalendarMonths)
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Profiles
//!
//! Each value type reads its profile with `parse_lexical`, and converts only from a lexical form its own profile read.
//!
//! - [`iso::Duration::parse_lexical`] reads ISO 8601-1 clause 5.5.2, the format with designators. It takes no sign, and
//!   weeks stand alone. Only the last element may carry a fraction, after a comma or a full stop, with a digit on each
//!   side.
//! - [`xsd::Duration::parse_lexical`] reads the XSD 1.1 Part 2 `duration`. It takes an optional minus sign and no
//!   weeks. Only seconds may carry a fraction, after a full stop, with a digit on each side.
//! - [`xsd::DayTimeDuration::parse_lexical`] reads `dayTimeDuration`, the `duration` forms with only days and a time
//!   part.
//! - [`xsd::YearMonthDuration::parse_lexical`] reads `yearMonthDuration`, the `duration` forms with only years and
//!   months.
//!
//! Every profile takes uppercase designators only, and none reads the alternative format (`P0003-06-04T12:30:05`).
//! [How tempora follows its standards](https://github.com/mskvarc/tempora/blob/main/docs/standards.md) shows what each
//! profile does with unusual input, and the clause that decides it.
//!
//! ```
//! use tempora::{iso, xsd};
//!
//! assert!(iso::Duration::parse_lexical("PT0,5S").is_ok());
//! assert!(iso::Duration::parse_lexical("P1DT2.5H").is_ok());
//! assert!(iso::Duration::parse_lexical("P1.5DT2H").is_err());
//! assert!(iso::Duration::parse_lexical("-P1D").is_err());
//! assert!(iso::Duration::parse_lexical("P1W2D").is_err());
//!
//! assert!(xsd::Duration::parse_lexical("-P1D").is_ok());
//! assert!(xsd::Duration::parse_lexical("PT5.S").is_err());
//! assert!(xsd::Duration::parse_lexical("PT0,5S").is_err());
//! assert!(xsd::Duration::parse_lexical("P1W").is_err());
//! ```
//!
//! # Bounds
//!
//! A number that does not fit its type is an error.
//!
//! - [`Decimal`] is the number of every [`iso`] component and of XSD seconds. It holds up to 38 fractional digits, and
//!   its digits, read as one integer without trailing fractional zeros, fit in a `u128`.
//! - XSD months go up to `u64::MAX`.
//! - [`utc_without_leap_seconds::length`] refuses a fraction finer than a nanosecond and a length past
//!   `core::time::Duration::MAX`.
//!
//! # What tempora does not do
//!
//! - Arithmetic. Durations do not add to each other. Adding one to a date or a time needs an instant to anchor on, and
//!   belongs in a date and time library.
//! - The extensions of ISO 8601-2, such as negative durations, weeks beside other units and a fraction on any
//!   component.
//! - The alternative format, time intervals and recurring time intervals.
//! - XSD's whitespace processing. The caller collapses a schema value's whitespace (XSD 1.1 Part 2 3.3.6.3) before
//!   reading it.
//!
//! # Feature flags
//!
//! - `serde`, off by default. Every duration serializes as its canonical text and deserializes from any lexical form
//!   its `FromStr` reads. A [`Decimal`] serializes and deserializes in plain notation. Neither allocates, whatever the
//!   serializer. A refused string reports the typed error's message.
//!
//! ```
//! # #[cfg(feature = "serde")]
//! # {
//! use tempora::xsd::Duration;
//!
//! let duration: Duration = serde_json::from_str(r#""-P1DT24H""#)?;
//! assert_eq!(serde_json::to_string(&duration)?, r#""-P2D""#);
//!
//! let error = serde_json::from_str::<Duration>(r#""P1W""#).unwrap_err();
//! assert_eq!(
//!     error.to_string(),
//!     "not an xsd:duration: expected a digit or a designator (Y, M or D) at position 2 at line 1 column 5"
//! );
//! # }
//! # Ok::<(), serde_json::Error>(())
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]
#![no_std]

mod decimal;
pub mod iso;
pub mod lexical;
#[cfg(feature = "serde")]
mod serde;
mod sign;
mod text;
mod unit;
pub mod utc_without_leap_seconds;
pub mod xsd;

pub use decimal::{Decimal, DecimalOutOfRange, ParseDecimalError};
pub use sign::Sign;
pub use unit::{TimeScale, Unit};

#[cfg(all(doctest, feature = "serde"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

//! XSD 1.1 Part 2 durations, `duration` (3.3.6) and the datatypes derived from it, `dayTimeDuration` (3.4.27) and
//! `yearMonthDuration` (3.4.26).
//!
//! The lexical forms are ISO 8601's format with designators plus an optional minus sign, without weeks, and with a
//! fraction on seconds only. The fraction needs a digit on each side of its full stop, so neither `PT.5S` nor `PT5.S` is
//! valid. The production for the seconds in 3.3.6.2 would allow both, but the regular expressions of the same section
//! refuse them, and so does the W3C test suite.
//!
//! A value has whole months and exact seconds, which share one sign (3.3.6.1). A year is 12 months and a day 86,400
//! seconds, so `P1Y` equals `P12M` and `P1D` equals `PT24H`, but `P1M` does not equal `P30D`. A `duration` is partially
//! ordered, and the derived datatypes are totally ordered.
//!
//! Durations with different months or seconds are never equal, even where they reach the same instants from all four
//! reference dates of 3.3.6.1. `P400Y` and `P146097D` do, and `partial_cmp` gives `None` for them. The definition of the
//! order in 3.3.6.1 would make such a pair equal, but the same section says that two durations are equal if and only if
//! they are identical, and the crate follows that sentence.
//!
//! ```
//! use tempora::xsd::Duration;
//!
//! let duration: Duration = "-P9Y12M1DT24H01M1.0001S".parse()?;
//! assert_eq!(duration.to_string(), "-P10Y2DT1M1.0001S");
//! assert_eq!("P1Y".parse::<Duration>()?, "P12M".parse::<Duration>()?);
//! assert_eq!(
//!     "P1M".parse::<Duration>()?.partial_cmp(&"P30D".parse()?),
//!     None
//! );
//! assert_ne!(
//!     "P400Y".parse::<Duration>()?,
//!     "P146097D".parse::<Duration>()?
//! );
//! assert_eq!(
//!     "P400Y"
//!         .parse::<Duration>()?
//!         .partial_cmp(&"P146097D".parse()?),
//!     None
//! );
//! # Ok::<(), tempora::xsd::ParseError>(())
//! ```

mod canonical;
mod day_time_duration;
mod duration;
mod error;
mod iso_conversion;
mod order;
mod properties;
mod year_month_duration;

pub use day_time_duration::DayTimeDuration;
pub use duration::Duration;
pub use error::{FromIsoError, NegativeDuration, NotDayTimeDuration, NotYearMonthDuration, OutOfRange, ParseError};
pub use year_month_duration::YearMonthDuration;

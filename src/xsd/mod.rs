//! XSD 1.1 Part 2 durations, `duration` (3.3.6) and the datatypes derived from it, `dayTimeDuration` (3.4.27) and
//! `yearMonthDuration` (3.4.26).
//!
//! The lexical forms are ISO 8601's format with designators plus an optional minus sign, without weeks, and with a
//! fraction on seconds only. A digit is needed on at least one side of the full stop, so `PT.5S` and `PT5.S` are both
//! valid.
//!
//! A value has whole months and exact seconds, which share one sign (3.3.6.1). A year is 12 months and a day 86,400
//! seconds, so `P1Y` equals `P12M` and `P1D` equals `PT24H`, but `P1M` does not equal `P30D`. A `duration` is partially
//! ordered, and the derived datatypes are totally ordered.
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

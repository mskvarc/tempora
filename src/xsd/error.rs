use crate::lexical::SyntaxError;
use core::{error::Error, fmt};

/// A duration whose property exceeds what an XSD value holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OutOfRange {
    /// The months exceed `u64::MAX`.
    Months,
    /// The seconds are outside what a [`Decimal`](crate::Decimal) holds.
    Seconds,
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            OutOfRange::Months => "months out of range: above 18446744073709551615",
            OutOfRange::Seconds => "seconds out of range: their digits exceed 2^128 - 1 or they have more than 38 fractional digits",
        })
    }
}

impl Error for OutOfRange {}

/// A text that is not a lexical form of the XSD datatype read, or whose value is out of range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParseError {
    /// The text is not a lexical form of the datatype.
    Syntax(SyntaxError),
    /// The value's months or seconds exceed what an XSD value holds.
    OutOfRange(OutOfRange),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Syntax(error) => fmt::Display::fmt(error, f),
            ParseError::OutOfRange(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl Error for ParseError {}

impl From<SyntaxError> for ParseError {
    fn from(error: SyntaxError) -> ParseError {
        ParseError::Syntax(error)
    }
}

impl From<OutOfRange> for ParseError {
    fn from(error: OutOfRange) -> ParseError {
        ParseError::OutOfRange(error)
    }
}

/// A `duration` with months, which is not a `dayTimeDuration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotDayTimeDuration;

impl fmt::Display for NotDayTimeDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not an xsd:dayTimeDuration: the duration has months")
    }
}

impl Error for NotDayTimeDuration {}

/// A `duration` with seconds, which is not a `yearMonthDuration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotYearMonthDuration;

impl fmt::Display for NotYearMonthDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not an xsd:yearMonthDuration: the duration has seconds")
    }
}

impl Error for NotYearMonthDuration {}

/// An ISO 8601 duration that has no XSD value of the datatype asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FromIsoError {
    /// The years and months do not make a whole number of months.
    NotWholeMonths,
    /// The months or seconds exceed what an XSD value holds.
    OutOfRange(OutOfRange),
    /// A `dayTimeDuration` was asked for, and the duration has years or months.
    NotDayTimeDuration,
    /// A `yearMonthDuration` was asked for, and the duration has weeks, days, hours, minutes or seconds.
    NotYearMonthDuration,
}

impl fmt::Display for FromIsoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FromIsoError::NotWholeMonths => f.write_str("not whole months: the years and months make a fraction of a month"),
            FromIsoError::OutOfRange(error) => fmt::Display::fmt(error, f),
            FromIsoError::NotDayTimeDuration => f.write_str("not an xsd:dayTimeDuration: the duration has years or months"),
            FromIsoError::NotYearMonthDuration => f.write_str("not an xsd:yearMonthDuration: the duration has weeks, days, hours, minutes or seconds"),
        }
    }
}

impl Error for FromIsoError {}

impl From<OutOfRange> for FromIsoError {
    fn from(error: OutOfRange) -> FromIsoError {
        FromIsoError::OutOfRange(error)
    }
}

/// A negative XSD duration, which has no ISO 8601 value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NegativeDuration;

impl fmt::Display for NegativeDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("negative duration: an ISO 8601 duration is non-negative")
    }
}

impl Error for NegativeDuration {}

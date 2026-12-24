use crate::lexical::SyntaxError;

/// A duration whose property exceeds what an XSD value holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum OutOfRange {
    /// The months exceed `u64::MAX`.
    #[error("months out of range: above 18446744073709551615")]
    Months,
    /// The seconds are outside what a [`Decimal`](crate::Decimal) holds.
    #[error("seconds out of range: their digits exceed 2^128 - 1 or they have more than 38 fractional digits")]
    Seconds,
}

/// A text that is not a lexical form of the XSD datatype read, or whose value is out of range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ParseError {
    /// The text is not a lexical form of the datatype.
    #[error(transparent)]
    Syntax(#[from] SyntaxError),
    /// The value's months or seconds exceed what an XSD value holds.
    #[error(transparent)]
    OutOfRange(#[from] OutOfRange),
}

/// A `duration` with months, which is not a `dayTimeDuration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("not an xsd:dayTimeDuration: the duration has months")]
pub struct NotDayTimeDuration;

/// A `duration` with seconds, which is not a `yearMonthDuration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("not an xsd:yearMonthDuration: the duration has seconds")]
pub struct NotYearMonthDuration;

/// An ISO 8601 duration that has no XSD value of the datatype asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum FromIsoError {
    /// The years and months do not make a whole number of months.
    #[error("not whole months: the years and months make a fraction of a month")]
    NotWholeMonths,
    /// The months or seconds exceed what an XSD value holds.
    #[error(transparent)]
    OutOfRange(#[from] OutOfRange),
    /// A `dayTimeDuration` was asked for, and the duration has years or months.
    #[error("not an xsd:dayTimeDuration: the duration has years or months")]
    NotDayTimeDuration,
    /// A `yearMonthDuration` was asked for, and the duration has weeks, days, hours, minutes or seconds.
    #[error("not an xsd:yearMonthDuration: the duration has weeks, days, hours, minutes or seconds")]
    NotYearMonthDuration,
}

/// A negative XSD duration, which has no ISO 8601 value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("negative duration: an ISO 8601 duration is non-negative")]
pub struct NegativeDuration;

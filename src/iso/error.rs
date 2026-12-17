use crate::{lexical::SyntaxError, unit::Unit};

/// A text that is not an ISO 8601 duration, or one whose component a [`Decimal`](crate::Decimal) does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ParseError {
    /// The text is not an ISO 8601 duration.
    #[error(transparent)]
    Syntax(#[from] SyntaxError),
    /// A number is outside what a [`Decimal`](crate::Decimal) holds.
    #[error("{unit} out of range: the number's digits exceed 2^128 - 1 or it has more than 38 fractional digits")]
    OutOfRange {
        /// The unit of the component.
        unit: Unit,
    },
}

/// Components that break an invariant of an ISO 8601 duration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum BuildError {
    /// Weeks beside another non-zero component.
    #[error("weeks with another component: ISO 8601 writes weeks alone")]
    WeeksCombined,
    /// A fraction on a component other than the lowest non-zero one.
    #[error("fraction on {unit}: only the lowest non-zero component may have one")]
    FractionBeforeLowest {
        /// The unit whose component has the fraction.
        unit: Unit,
    },
}

use crate::{lexical::SyntaxError, unit::Unit};
use core::{error::Error, fmt};

/// A text that is not an ISO 8601 duration, or one whose component a [`Decimal`](crate::Decimal) does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParseError {
    /// The text is not an ISO 8601 duration.
    Syntax(SyntaxError),
    /// A number is outside what a [`Decimal`](crate::Decimal) holds.
    OutOfRange {
        /// The unit of the component.
        unit: Unit,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Syntax(error) => fmt::Display::fmt(error, f),
            ParseError::OutOfRange { unit } => write!(
                f,
                "{unit} out of range: the number's digits exceed 2^128 - 1 or it has more than 38 fractional digits"
            ),
        }
    }
}

impl Error for ParseError {}

impl From<SyntaxError> for ParseError {
    fn from(error: SyntaxError) -> ParseError {
        ParseError::Syntax(error)
    }
}

/// Components that break an invariant of an ISO 8601 duration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BuildError {
    /// Weeks beside another non-zero component.
    WeeksCombined,
    /// A fraction on a component other than the lowest non-zero one.
    FractionBeforeLowest {
        /// The unit whose component has the fraction.
        unit: Unit,
    },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::WeeksCombined => f.write_str("weeks with another component: ISO 8601 writes weeks alone"),
            BuildError::FractionBeforeLowest { unit } => write!(f, "fraction on {unit}: only the lowest non-zero component may have one"),
        }
    }
}

impl Error for BuildError {}

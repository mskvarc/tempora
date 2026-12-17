//! Durations as written, with the sign and each element's number kept as digits.
//!
//! Reading borrows the text and converts no number, so a lexical form has no bound. A 41-digit year is a well-formed
//! ISO 8601 duration. Numbers convert on request, and the value types of the profiles set the bounds.

mod error;
pub(crate) mod grammar;
pub(crate) mod rules;

pub use error::{Expected, SyntaxError, Token};

use crate::{
    decimal::{self, Decimal, DecimalOutOfRange},
    sign::Sign,
    unit::Unit,
};
use core::{
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
};

/// The rules one standard sets for the duration grammar. `Display` writes the name a syntax error uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Profile {
    /// The ISO 8601-1 format with designators.
    Iso8601,
    /// The XSD 1.1 `duration`.
    XsdDuration,
    /// The XSD 1.1 `dayTimeDuration`.
    XsdDayTimeDuration,
    /// The XSD 1.1 `yearMonthDuration`.
    XsdYearMonthDuration,
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Profile::Iso8601 => "ISO 8601 duration",
            Profile::XsdDuration => "xsd:duration",
            Profile::XsdDayTimeDuration => "xsd:dayTimeDuration",
            Profile::XsdYearMonthDuration => "xsd:yearMonthDuration",
        })
    }
}

/// The decimal sign between a number's integer and fraction digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DecimalSign {
    /// A comma.
    Comma,
    /// A full stop. XSD 1.1 allows no other decimal sign.
    FullStop,
}

/// A run of ASCII digits as written, with leading zeros.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digits<'a>(&'a str);

impl<'a> Digits<'a> {
    /// The digits as written.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0
    }

    /// Whether there are no digits.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The digits as an integer, or `None` above `u128::MAX`. No digits give zero.
    #[must_use]
    pub fn to_u128(&self) -> Option<u128> {
        decimal::integer_from_digits(self.0.as_bytes(), &[])
    }
}

/// A number as written, with integer digits and optionally a decimal sign and fraction digits. XSD allows either run of
/// digits to be empty, as in `.5` and `5.`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Number<'a>(&'a str);

impl<'a> Number<'a> {
    /// The integer digits.
    #[must_use]
    pub const fn integer(&self) -> Digits<'a> {
        match self.decimal_sign() {
            Some((at, _)) => Digits(self.0.split_at(at).0),
            None => Digits(self.0),
        }
    }

    /// The decimal sign and the fraction digits, if the number has a decimal sign.
    #[must_use]
    pub const fn fraction(&self) -> Option<(DecimalSign, Digits<'a>)> {
        match self.decimal_sign() {
            Some((at, sign)) => Some((sign, Digits(self.0.split_at(at + 1).1))),
            None => None,
        }
    }

    /// The number as written.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0
    }

    /// The number as an exact decimal. Leading zeros and trailing fractional zeros do not count toward the bound.
    ///
    /// # Errors
    ///
    /// [`DecimalOutOfRange`] when the number is outside what a [`Decimal`] holds.
    pub fn to_decimal(&self) -> Result<Decimal, DecimalOutOfRange> {
        match self.decimal_sign() {
            Some((at, _)) => Decimal::from_digits(self.0.split_at(at).0.as_bytes(), Some(self.0.split_at(at + 1).1.as_bytes())),
            None => Decimal::from_digits(self.0.as_bytes(), None),
        }
    }

    const fn decimal_sign(&self) -> Option<(usize, DecimalSign)> {
        let bytes = self.0.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            match bytes[at] {
                b',' => return Some((at, DecimalSign::Comma)),
                b'.' => return Some((at, DecimalSign::FullStop)),
                _ => at += 1,
            }
        }
        None
    }
}

/// One element of a duration. It has a number and the unit its designator names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Element<'a> {
    unit: Unit,
    number: Number<'a>,
}

impl<'a> Element<'a> {
    /// The unit the designator names.
    #[must_use]
    pub const fn unit(&self) -> Unit {
        self.unit
    }

    /// The number before the designator.
    #[must_use]
    pub const fn number(&self) -> Number<'a> {
        self.number
    }
}

/// A duration as written, read by the profile of the datatype whose value is `V`.
///
/// A lexical form converts only into the value of the datatype that read it. Two lexical forms are equal when their
/// texts are.
///
/// ```
/// use tempora::{Unit, iso, lexical::DecimalSign};
///
/// let lexical = iso::Duration::parse_lexical("P1DT0,5S")?;
/// let seconds = lexical
///     .element(Unit::Seconds)
///     .map(|element| element.number());
/// assert_eq!(seconds.map(|number| number.as_str()), Some("0,5"));
/// assert_eq!(
///     seconds
///         .and_then(|number| number.fraction())
///         .map(|(sign, _)| sign),
///     Some(DecimalSign::Comma)
/// );
/// assert_eq!(lexical.elements().count(), 2);
/// # Ok::<(), tempora::lexical::SyntaxError>(())
/// ```
pub struct Lexical<'a, V> {
    text: &'a str,
    sign: Sign,
    numbers: [Option<Number<'a>>; Unit::ALL.len()],
    value: PhantomData<fn() -> V>,
}

impl<'a, V> Lexical<'a, V> {
    const fn new(text: &'a str) -> Lexical<'a, V> {
        Lexical {
            text,
            sign: Sign::Positive,
            numbers: [None; Unit::ALL.len()],
            value: PhantomData,
        }
    }

    /// The whole duration as written.
    #[must_use]
    pub const fn text(&self) -> &'a str {
        self.text
    }

    /// The sign before the duration designator.
    #[must_use]
    pub const fn sign(&self) -> Sign {
        self.sign
    }

    /// The element written for `unit`, if any.
    #[must_use]
    pub const fn element(&self, unit: Unit) -> Option<Element<'a>> {
        match self.numbers[unit.index()] {
            Some(number) => Some(Element { unit, number }),
            None => None,
        }
    }

    /// The elements in written order.
    pub fn elements(&self) -> impl Iterator<Item = Element<'a>> + use<'a, V> {
        let numbers = self.numbers;
        Unit::ALL
            .into_iter()
            .zip(numbers)
            .filter_map(|(unit, number)| number.map(|number| Element { unit, number }))
    }
}

impl<V> fmt::Debug for Lexical<'_, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Lexical").field(&self.text).finish()
    }
}

impl<'a, V> Clone for Lexical<'a, V> {
    fn clone(&self) -> Lexical<'a, V> {
        *self
    }
}

impl<V> Copy for Lexical<'_, V> {}

impl<V> PartialEq for Lexical<'_, V> {
    fn eq(&self, other: &Lexical<'_, V>) -> bool {
        self.text == other.text
    }
}

impl<V> Eq for Lexical<'_, V> {}

impl<V> Hash for Lexical<'_, V> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

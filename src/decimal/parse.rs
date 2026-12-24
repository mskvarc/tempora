use crate::decimal::{Decimal, DecimalOutOfRange};
use core::{error::Error, fmt, str::FromStr};

const U64_DIGITS: usize = 19;

/// A text that is not a decimal in plain notation, or whose number a [`Decimal`] does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParseDecimalError {
    /// The text is not digits, then optionally a full stop and digits. From [`Decimal::from_digits`], a run holds a
    /// character that is not an ASCII digit.
    Syntax {
        /// The byte offset of the first character that does not fit, or the text's length when the text ends early.
        /// [`Decimal::from_digits`] counts as if the runs were one text with a decimal sign between them.
        position: usize,
    },
    /// The number is outside what a [`Decimal`] holds.
    OutOfRange(DecimalOutOfRange),
}

impl fmt::Display for ParseDecimalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseDecimalError::Syntax { position } => write!(
                f,
                "not a decimal: expected digits, then optionally a full stop and digits; reading stopped at position {position}"
            ),
            ParseDecimalError::OutOfRange(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl Error for ParseDecimalError {}

impl From<DecimalOutOfRange> for ParseDecimalError {
    fn from(error: DecimalOutOfRange) -> ParseDecimalError {
        ParseDecimalError::OutOfRange(error)
    }
}

impl Decimal {
    /// The decimal with the digits `integer` before the decimal sign and `fraction` after it.
    ///
    /// Either run may be empty, and an empty run counts as zero. Leading zeros and trailing fractional zeros do not
    /// count toward the bound.
    ///
    /// ```
    /// use tempora::{Decimal, ParseDecimalError};
    ///
    /// assert_eq!(Decimal::from_digits("007", "50")?, Decimal::new(75, 1)?);
    /// assert_eq!(Decimal::from_digits("", "5")?, Decimal::new(5, 1)?);
    /// assert_eq!(
    ///     Decimal::from_digits("12", "3e4"),
    ///     Err(ParseDecimalError::Syntax { position: 4 })
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`ParseDecimalError::Syntax`] when a run holds anything but ASCII digits. Its position counts in `integer`, one
    /// decimal sign and `fraction` written together. [`ParseDecimalError::OutOfRange`] when the number is outside what
    /// a [`Decimal`] holds.
    pub fn from_digits(integer: &str, fraction: &str) -> Result<Decimal, ParseDecimalError> {
        let integer_digits = leading_digits(integer.as_bytes());
        if integer_digits != integer.len() {
            return Err(ParseDecimalError::Syntax { position: integer_digits });
        }
        let fraction_digits = leading_digits(fraction.as_bytes());
        if fraction_digits != fraction.len() {
            return Err(ParseDecimalError::Syntax {
                position: integer.len() + 1 + fraction_digits,
            });
        }
        Ok(Decimal::from_ascii_digits(integer.as_bytes(), Some(fraction.as_bytes()))?)
    }

    #[inline]
    pub(crate) fn from_ascii_digits(integer: &[u8], fraction: Option<&[u8]>) -> Result<Decimal, DecimalOutOfRange> {
        let Some(mut fraction) = fraction else {
            return integer_from_digits(integer, &[]).map(Decimal::from_integer).ok_or(DecimalOutOfRange);
        };
        while let [rest @ .., b'0'] = fraction {
            fraction = rest;
        }
        let scale = u8::try_from(fraction.len()).map_err(|_| DecimalOutOfRange)?;
        let mantissa = integer_from_digits(integer, fraction).ok_or(DecimalOutOfRange)?;
        Decimal::from_normal_form(mantissa, scale)
    }
}

#[inline]
pub(crate) fn integer_from_digits(high: &[u8], low: &[u8]) -> Option<u128> {
    if high.len() + low.len() <= U64_DIGITS {
        let small = |value: u64, digit: &u8| value * 10 + u64::from(digit - b'0');
        return Some(u128::from(low.iter().fold(high.iter().fold(0, small), small)));
    }
    let wide = |value: u128, digit: &u8| value.checked_mul(10)?.checked_add(u128::from(digit - b'0'));
    low.iter().try_fold(high.iter().try_fold(0, wide)?, wide)
}

impl FromStr for Decimal {
    type Err = ParseDecimalError;

    fn from_str(text: &str) -> Result<Decimal, ParseDecimalError> {
        let bytes = text.as_bytes();
        let (integer, rest) = bytes.split_at(leading_digits(bytes));
        if integer.is_empty() {
            return Err(ParseDecimalError::Syntax { position: 0 });
        }
        let fraction = match rest {
            [] => None,
            [b'.', fraction @ ..] => {
                let digits = leading_digits(fraction);
                if digits == 0 || digits != fraction.len() {
                    return Err(ParseDecimalError::Syntax {
                        position: integer.len() + 1 + digits,
                    });
                }
                Some(fraction)
            }
            [_, ..] => return Err(ParseDecimalError::Syntax { position: integer.len() }),
        };
        Ok(Decimal::from_ascii_digits(integer, fraction)?)
    }
}

#[inline]
pub(crate) fn leading_digits(bytes: &[u8]) -> usize {
    bytes.iter().position(|byte| !byte.is_ascii_digit()).unwrap_or(bytes.len())
}

use crate::{
    decimal::Decimal,
    lexical::{
        Lexical,
        SyntaxError,
        grammar,
        rules::{Profiled, Rules},
    },
    sign::Sign,
    xsd::{
        duration::Duration,
        error::{NotYearMonthDuration, ParseError},
        properties,
    },
};
use core::str::FromStr;

/// An XSD 1.1 `yearMonthDuration` value. It has whole months with a sign.
///
/// Zero is positive, so `-P0Y` equals `P0M`. Equality and hashing compare the sign and the months, so `P1Y` equals
/// `P12M`. The order is total.
///
/// ```
/// use tempora::xsd::YearMonthDuration;
///
/// let duration: YearMonthDuration = "P1Y14M".parse()?;
/// assert_eq!(duration.to_string(), "P2Y2M");
/// assert_eq!("-P0Y".parse::<YearMonthDuration>()?.to_string(), "P0M");
/// # Ok::<(), tempora::xsd::ParseError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct YearMonthDuration {
    sign: Sign,
    months: u32,
}

impl YearMonthDuration {
    /// The zero duration, written `P0M`.
    pub const ZERO: YearMonthDuration = YearMonthDuration {
        sign: Sign::Positive,
        months: 0,
    };

    /// Reads `text` as an XSD `yearMonthDuration`, keeping each number as written.
    ///
    /// ```
    /// use tempora::{Sign, Unit, lexical::Token, xsd::YearMonthDuration};
    ///
    /// let lexical = YearMonthDuration::parse_lexical("-P1Y2M")?;
    /// assert_eq!(lexical.sign(), Sign::Negative);
    ///
    /// let error = YearMonthDuration::parse_lexical("P1D").unwrap_err();
    /// assert_eq!(error.position(), 2);
    /// assert!(!error.expected().contains(Token::Designator(Unit::Days)));
    /// # Ok::<(), tempora::lexical::SyntaxError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`SyntaxError`] when `text` is not a lexical form of `yearMonthDuration`.
    pub fn parse_lexical(text: &str) -> Result<Lexical<'_, YearMonthDuration>, SyntaxError> {
        grammar::read::<YearMonthDuration>(text)
    }

    /// The duration of `months` with `sign`. Zero is positive whatever `sign` is.
    #[must_use]
    pub const fn new(sign: Sign, months: u32) -> YearMonthDuration {
        if months == 0 {
            YearMonthDuration::ZERO
        } else {
            YearMonthDuration { sign, months }
        }
    }

    /// The sign of the months.
    #[must_use]
    pub const fn sign(&self) -> Sign {
        self.sign
    }

    /// The months, without the sign.
    #[must_use]
    pub const fn months(&self) -> u32 {
        self.months
    }

    /// Whether the months are zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.months == 0
    }
}

impl Profiled for YearMonthDuration {
    const RULES: Rules = Rules::XSD_YEAR_MONTH_DURATION;
}

impl TryFrom<Lexical<'_, YearMonthDuration>> for YearMonthDuration {
    type Error = ParseError;

    #[inline]
    fn try_from(lexical: Lexical<'_, YearMonthDuration>) -> Result<YearMonthDuration, ParseError> {
        Ok(YearMonthDuration::new(lexical.sign(), properties::lexical_months(&lexical)?))
    }
}

impl FromStr for YearMonthDuration {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<YearMonthDuration, ParseError> {
        YearMonthDuration::try_from(YearMonthDuration::parse_lexical(text)?)
    }
}

impl From<YearMonthDuration> for Duration {
    fn from(duration: YearMonthDuration) -> Duration {
        Duration::new(duration.sign(), duration.months(), Decimal::ZERO)
    }
}

impl TryFrom<Duration> for YearMonthDuration {
    type Error = NotYearMonthDuration;

    fn try_from(duration: Duration) -> Result<YearMonthDuration, NotYearMonthDuration> {
        if duration.seconds().is_zero() {
            Ok(YearMonthDuration::new(duration.sign(), duration.months()))
        } else {
            Err(NotYearMonthDuration)
        }
    }
}

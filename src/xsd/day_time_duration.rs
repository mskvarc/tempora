use crate::{
    decimal::Decimal,
    lexical::{
        Lexical,
        SyntaxError,
        grammar,
        rules::{Profiled, Rules},
    },
    sign::Sign,
    utc_without_leap_seconds::{self, LengthError},
    xsd::{
        duration::Duration,
        error::{NotDayTimeDuration, ParseError},
        properties,
    },
};
use core::{str::FromStr, time};

/// An XSD 1.1 `dayTimeDuration` value. It has exact seconds with a sign.
///
/// Zero is positive, so `-PT0S` equals `PT0S`. Equality and hashing compare the sign and the seconds, so `P1D` equals
/// `PT24H`. The order is total.
///
/// ```
/// use tempora::xsd::DayTimeDuration;
///
/// let duration: DayTimeDuration = "PT36H".parse()?;
/// assert_eq!(duration.to_string(), "P1DT12H");
/// assert!(duration > "-P2D".parse()?);
/// # Ok::<(), tempora::xsd::ParseError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DayTimeDuration {
    sign: Sign,
    seconds: Decimal,
}

impl DayTimeDuration {
    /// The zero duration, written `PT0S`.
    pub const ZERO: DayTimeDuration = DayTimeDuration {
        sign: Sign::Positive,
        seconds: Decimal::ZERO,
    };

    /// Reads `text` as an XSD `dayTimeDuration`, keeping each number as written.
    ///
    /// ```
    /// use tempora::{Sign, Unit, lexical::Token, xsd::DayTimeDuration};
    ///
    /// let lexical = DayTimeDuration::parse_lexical("-P1DT0.5S")?;
    /// assert_eq!(lexical.sign(), Sign::Negative);
    ///
    /// let error = DayTimeDuration::parse_lexical("P1Y").unwrap_err();
    /// assert_eq!(error.position(), 2);
    /// assert!(!error.expected().contains(Token::Designator(Unit::Years)));
    /// # Ok::<(), tempora::lexical::SyntaxError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`SyntaxError`] when `text` is not a lexical form of `dayTimeDuration`.
    pub fn parse_lexical(text: &str) -> Result<Lexical<'_, DayTimeDuration>, SyntaxError> {
        grammar::read::<DayTimeDuration>(text)
    }

    /// The duration of `seconds` with `sign`. Zero is positive whatever `sign` is.
    #[must_use]
    pub const fn new(sign: Sign, seconds: Decimal) -> DayTimeDuration {
        if seconds.is_zero() {
            DayTimeDuration::ZERO
        } else {
            DayTimeDuration { sign, seconds }
        }
    }

    /// The sign of the seconds.
    #[must_use]
    pub const fn sign(&self) -> Sign {
        self.sign
    }

    /// The seconds, without the sign.
    #[must_use]
    pub const fn seconds(&self) -> Decimal {
        self.seconds
    }

    /// Whether the seconds are zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.seconds.is_zero()
    }
}

impl Profiled for DayTimeDuration {
    const RULES: Rules = Rules::XSD_DAY_TIME_DURATION;
}

impl TryFrom<Lexical<'_, DayTimeDuration>> for DayTimeDuration {
    type Error = ParseError;

    #[inline]
    fn try_from(lexical: Lexical<'_, DayTimeDuration>) -> Result<DayTimeDuration, ParseError> {
        Ok(DayTimeDuration::new(lexical.sign(), properties::lexical_seconds(&lexical)?))
    }
}

impl FromStr for DayTimeDuration {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<DayTimeDuration, ParseError> {
        DayTimeDuration::try_from(DayTimeDuration::parse_lexical(text)?)
    }
}

impl From<time::Duration> for DayTimeDuration {
    fn from(duration: time::Duration) -> DayTimeDuration {
        DayTimeDuration::new(Sign::Positive, utc_without_leap_seconds::core_seconds(duration))
    }
}

impl TryFrom<DayTimeDuration> for time::Duration {
    type Error = LengthError;

    fn try_from(duration: DayTimeDuration) -> Result<time::Duration, LengthError> {
        match duration.sign() {
            Sign::Positive => utc_without_leap_seconds::core_duration(duration.seconds()),
            Sign::Negative => Err(LengthError::Negative),
        }
    }
}

impl From<DayTimeDuration> for Duration {
    fn from(duration: DayTimeDuration) -> Duration {
        Duration::new(duration.sign(), 0, duration.seconds())
    }
}

impl TryFrom<Duration> for DayTimeDuration {
    type Error = NotDayTimeDuration;

    fn try_from(duration: Duration) -> Result<DayTimeDuration, NotDayTimeDuration> {
        if duration.months() == 0 {
            Ok(DayTimeDuration::new(duration.sign(), duration.seconds()))
        } else {
            Err(NotDayTimeDuration)
        }
    }
}

use crate::{
    decimal::Decimal,
    lexical::{
        Lexical,
        SyntaxError,
        grammar,
        rules::{Profiled, Rules},
    },
    sign::Sign,
    utc_without_leap_seconds::LengthError,
    xsd::{
        day_time_duration::DayTimeDuration,
        error::{NotDayTimeDuration, ParseError},
        properties,
    },
};
use core::{str::FromStr, time};

/// An XSD 1.1 `duration` value. It has whole months and exact seconds that share one sign.
///
/// Zero is positive, so `-P0D` equals `PT0S`. Equality and hashing compare the sign, the months and the seconds, so
/// `P1Y` equals `P12M` and `P1D` equals `PT24H`. The order is partial, because `P1M` is longer than `P30D` in some
/// months and shorter in others.
///
/// `P400Y` and `P146097D` always have the same length, but `==` is `false` and `partial_cmp` gives `None` for them. The
/// definition of the order in XSD 1.1 Part 2 3.3.6.1 would make them equal, but the same section says that two
/// durations are equal if and only if they are identical.
///
/// ```
/// use tempora::xsd::Duration;
///
/// let duration: Duration = "P1Y2MT36H".parse()?;
/// assert_eq!(
///     (duration.months(), duration.seconds().integer_part()),
///     (14, 129_600)
/// );
/// assert_eq!(duration.to_string(), "P1Y2M1DT12H");
/// assert_eq!("-P0D".parse::<Duration>()?, Duration::ZERO);
/// assert!(duration > "P1Y2M".parse()?);
///
/// let years: Duration = "P400Y".parse()?;
/// assert_eq!(years.partial_cmp(&"P146097D".parse()?), None);
/// # Ok::<(), tempora::xsd::ParseError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Duration {
    sign: Sign,
    months: u64,
    seconds: Decimal,
}

impl Duration {
    /// The zero duration, written `PT0S`.
    pub const ZERO: Duration = Duration {
        sign: Sign::Positive,
        months: 0,
        seconds: Decimal::ZERO,
    };

    /// Reads `text` as an XSD `duration`, keeping each number as written.
    ///
    /// ```
    /// use tempora::{Sign, Unit, lexical::Token, xsd::Duration};
    ///
    /// let lexical = Duration::parse_lexical("-PT0.5S")?;
    /// assert_eq!(lexical.sign(), Sign::Negative);
    /// assert_eq!(
    ///     lexical
    ///         .element(Unit::Seconds)
    ///         .map(|element| element.number().as_str()),
    ///     Some("0.5")
    /// );
    ///
    /// let error = Duration::parse_lexical("P1W").unwrap_err();
    /// assert_eq!(error.position(), 2);
    /// assert!(!error.expected().contains(Token::Designator(Unit::Weeks)));
    /// # Ok::<(), tempora::lexical::SyntaxError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`SyntaxError`] when `text` is not a lexical form of `duration`.
    pub fn parse_lexical(text: &str) -> Result<Lexical<'_, Duration>, SyntaxError> {
        grammar::read::<Duration>(text)
    }

    /// The duration of `months` and `seconds`, both with `sign`. Zero is positive whatever `sign` is.
    #[must_use]
    pub const fn new(sign: Sign, months: u64, seconds: Decimal) -> Duration {
        if months == 0 && seconds.is_zero() {
            Duration::ZERO
        } else {
            Duration { sign, months, seconds }
        }
    }

    /// The sign of the months and the seconds.
    #[must_use]
    pub const fn sign(&self) -> Sign {
        self.sign
    }

    /// The months, without the sign.
    #[must_use]
    pub const fn months(&self) -> u64 {
        self.months
    }

    /// The seconds, without the sign.
    #[must_use]
    pub const fn seconds(&self) -> Decimal {
        self.seconds
    }

    /// Whether the months and the seconds are zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.months == 0 && self.seconds.is_zero()
    }
}

impl Profiled for Duration {
    const RULES: Rules = Rules::XSD_DURATION;
}

impl TryFrom<Lexical<'_, Duration>> for Duration {
    type Error = ParseError;

    #[inline]
    fn try_from(lexical: Lexical<'_, Duration>) -> Result<Duration, ParseError> {
        let months = properties::lexical_months(&lexical)?;
        let seconds = properties::lexical_seconds(&lexical)?;
        Ok(Duration::new(lexical.sign(), months, seconds))
    }
}

impl FromStr for Duration {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Duration, ParseError> {
        Duration::try_from(Duration::parse_lexical(text)?)
    }
}

impl From<time::Duration> for Duration {
    fn from(duration: time::Duration) -> Duration {
        Duration::from(DayTimeDuration::from(duration))
    }
}

impl TryFrom<Duration> for time::Duration {
    type Error = LengthError;

    fn try_from(duration: Duration) -> Result<time::Duration, LengthError> {
        let day_time = DayTimeDuration::try_from(duration).map_err(|NotDayTimeDuration| LengthError::CalendarMonths)?;
        time::Duration::try_from(day_time)
    }
}

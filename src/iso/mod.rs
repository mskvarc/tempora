//! ISO 8601-1 durations in the format with designators.
//!
//! A duration is `P`, then either weeks alone or calendar elements (years, months, days) and, after `T`, clock elements
//! (hours, minutes, seconds), as ISO 8601-1 clause 5.5.2 defines it. Only the last element may carry a fraction, after
//! a comma or a full stop. There is no sign, no lowercase and no alternative format.

mod builder;
mod canonical;
mod error;

pub use builder::Builder;
pub use error::{BuildError, ParseError};

use crate::{
    decimal::{Decimal, DecimalOutOfRange},
    lexical::{
        Lexical,
        SyntaxError,
        grammar::{self, Elements, NumberRead},
        rules::{Profiled, Rules},
    },
    unit::{DAYS_PER_WEEK, MONTHS_PER_YEAR, TimeScale, Unit},
    utc_without_leap_seconds,
};
use core::{str::FromStr, time};

/// An ISO 8601 duration with one exact, non-negative component per time scale unit.
///
/// Weeks stand alone, and only the lowest non-zero component may carry a fraction. ISO 8601 gives no unit above the
/// second a fixed length, so equality and hashing compare components. `PT7.50S` equals `PT7.5S`, but `PT60M` does not
/// equal `PT1H`.
///
/// ```
/// use tempora::iso::Duration;
///
/// let duration: Duration = "PT0,50S".parse()?;
/// assert_eq!(duration.to_string(), "PT0.5S");
/// assert_ne!("PT60M".parse::<Duration>()?, "PT1H".parse::<Duration>()?);
/// # Ok::<(), tempora::iso::ParseError>(())
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Duration {
    components: [Decimal; Unit::ALL.len()],
}

impl Duration {
    /// The zero duration, written `PT0S`.
    pub const ZERO: Duration = Duration {
        components: [Decimal::ZERO; Unit::ALL.len()],
    };

    /// Reads `text` as an ISO 8601 duration, keeping each number as written.
    ///
    /// ```
    /// use tempora::{iso::Duration, lexical::Token};
    ///
    /// assert_eq!(
    ///     Duration::parse_lexical("P1Y2M10DT2H30M")?
    ///         .elements()
    ///         .count(),
    ///     5
    /// );
    ///
    /// let error = Duration::parse_lexical("P1W2D").unwrap_err();
    /// assert_eq!(error.position(), 3);
    /// assert!(error.expected().tokens().eq([Token::End]));
    /// # Ok::<(), tempora::lexical::SyntaxError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`SyntaxError`] when `text` is not a duration of the profile.
    pub fn parse_lexical(text: &str) -> Result<Lexical<'_, Duration>, SyntaxError> {
        grammar::read::<Duration>(text)
    }

    /// The duration whose only component is `value` in `unit`.
    #[must_use]
    pub const fn of(unit: Unit, value: Decimal) -> Duration {
        Duration::ZERO.with(unit, value)
    }

    /// The component of `unit`. It is zero when the unit is absent.
    #[must_use]
    pub const fn get(&self, unit: Unit) -> Decimal {
        self.components[unit.index()]
    }

    /// Whether every component is zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        let mut index = 0;
        while index < self.components.len() {
            if !self.components[index].is_zero() {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Whether a component on `scale` is not zero.
    #[must_use]
    pub const fn has(&self, scale: TimeScale) -> bool {
        let mut index = 0;
        while index < Unit::ALL.len() {
            let unit = Unit::ALL[index];
            if unit.is_on(scale) && !self.get(unit).is_zero() {
                return true;
            }
            index += 1;
        }
        false
    }

    /// The duration with its years carried into months at 12 months a year. `P1Y2M` gives `P14M`, and `P0.1Y` gives
    /// `P1.2M`.
    ///
    /// # Errors
    ///
    /// [`DecimalOutOfRange`] when the months exceed what a [`Decimal`] holds.
    pub fn with_years_as_months(self) -> Result<Duration, DecimalOutOfRange> {
        let months = self.months_with_years().ok_or(DecimalOutOfRange)?;
        Ok(self.with(Unit::Years, Decimal::ZERO).with(Unit::Months, months))
    }

    /// The duration with its weeks carried into days at 7 days a week. `P2W` gives `P14D`, and `P1.5W` gives `P10.5D`.
    ///
    /// # Errors
    ///
    /// [`DecimalOutOfRange`] when the days exceed what a [`Decimal`] holds.
    pub fn with_weeks_as_days(self) -> Result<Duration, DecimalOutOfRange> {
        let days = self.days_with_weeks().ok_or(DecimalOutOfRange)?;
        Ok(self.with(Unit::Weeks, Decimal::ZERO).with(Unit::Days, days))
    }

    pub(crate) fn months_with_years(&self) -> Option<Decimal> {
        self.get(Unit::Years).checked_mul_integer(MONTHS_PER_YEAR)?.checked_add(self.get(Unit::Months))
    }

    pub(crate) const fn has_months(&self) -> bool {
        !self.get(Unit::Years).is_zero() || !self.get(Unit::Months).is_zero()
    }

    pub(crate) const fn with(self, unit: Unit, value: Decimal) -> Duration {
        let mut components = self.components;
        components[unit.index()] = value;
        Duration { components }
    }

    fn days_with_weeks(&self) -> Option<Decimal> {
        self.get(Unit::Weeks).checked_mul_integer(DAYS_PER_WEEK)?.checked_add(self.get(Unit::Days))
    }
}

impl Profiled for Duration {
    const RULES: Rules = Rules::ISO_8601;
}

impl TryFrom<Lexical<'_, Duration>> for Duration {
    type Error = ParseError;

    #[inline]
    fn try_from(lexical: Lexical<'_, Duration>) -> Result<Duration, ParseError> {
        let mut components = Duration::ZERO.components;
        for (unit, component) in Unit::ALL.into_iter().zip(&mut components) {
            if let Some(element) = lexical.element(unit) {
                *component = element.number().to_decimal().map_err(|DecimalOutOfRange| ParseError::OutOfRange { unit })?;
            }
        }
        Ok(Duration { components })
    }
}

impl From<time::Duration> for Duration {
    fn from(duration: time::Duration) -> Duration {
        Duration::of(Unit::Seconds, utc_without_leap_seconds::core_seconds(duration))
    }
}

impl FromStr for Duration {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Duration, ParseError> {
        let mut reading = Reading {
            components: Duration::ZERO.components,
            out_of_range: None,
        };
        grammar::read_into::<Duration>(text, &mut reading)?;
        match reading.out_of_range {
            Some(unit) => Err(ParseError::OutOfRange { unit }),
            None => Ok(Duration {
                components: reading.components,
            }),
        }
    }
}

struct Reading {
    components: [Decimal; Unit::ALL.len()],
    out_of_range: Option<Unit>,
}

impl<'a> Elements<'a> for Reading {
    #[inline]
    fn take(&mut self, unit: Unit, number: NumberRead<'a>) {
        match number.to_decimal() {
            Ok(component) => self.components[unit.index()] = component,
            Err(DecimalOutOfRange) => {
                self.out_of_range.get_or_insert(unit);
            }
        }
    }
}

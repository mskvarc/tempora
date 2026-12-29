//! Lengths under UTC without leap seconds, where a minute is 60 seconds, an hour 3,600, a day 86,400 and a week
//! 604,800.
//!
//! ISO 8601 gives no unit above the second a fixed length, so a length needs assumptions. POSIX time and XSD 1.1 count
//! seconds this way. Months and years have no length here.

use crate::{
    decimal::Decimal,
    iso,
    unit::{DAYS_PER_WEEK, Unit},
};
use core::{error::Error, fmt, time::Duration};

/// A duration whose length under UTC without leap seconds is not a [`core::time::Duration`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LengthError {
    /// The duration has years or months, which have no fixed length.
    CalendarMonths,
    /// The seconds have more than nine fractional digits.
    FinerThanNanosecond,
    /// The length exceeds what a [`core::time::Duration`] holds.
    OutOfRange,
    /// The duration is negative.
    Negative,
}

impl fmt::Display for LengthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LengthError::CalendarMonths => "no fixed length: the duration has years or months, and a month lasts 28 to 31 days",
            LengthError::FinerThanNanosecond => "finer than a nanosecond: the seconds have more than 9 fractional digits",
            LengthError::OutOfRange => "length out of range: above 18446744073709551615.999999999 seconds",
            LengthError::Negative => "negative duration: a core::time::Duration is non-negative",
        })
    }
}

impl Error for LengthError {}

const SECONDS_PER_MINUTE: u128 = 60;

const SECONDS_PER_HOUR: u128 = 3_600;

pub(crate) const SECONDS_PER_DAY: u128 = 86_400;

const SECONDS_PER_WEEK: u128 = DAYS_PER_WEEK * SECONDS_PER_DAY;

const NANOSECOND_DIGITS: u8 = 9;

/// The length of `duration` under UTC without leap seconds.
///
/// ```
/// use core::time::Duration;
/// use tempora::{
///     iso,
///     utc_without_leap_seconds::{self, LengthError},
/// };
///
/// let duration: iso::Duration = "P1DT1H1M1.5S".parse()?;
/// assert_eq!(
///     utc_without_leap_seconds::length(duration),
///     Ok(Duration::from_millis(90_061_500))
/// );
/// assert_eq!(
///     utc_without_leap_seconds::length("P1M".parse()?),
///     Err(LengthError::CalendarMonths)
/// );
/// # Ok::<(), tempora::iso::ParseError>(())
/// ```
///
/// # Errors
///
/// [`LengthError::CalendarMonths`] when the duration has years or months, [`LengthError::FinerThanNanosecond`] when the
/// seconds have more than nine fractional digits, and [`LengthError::OutOfRange`] when the length exceeds what a
/// [`core::time::Duration`] holds.
pub fn length(duration: iso::Duration) -> Result<Duration, LengthError> {
    if duration.has_months() {
        return Err(LengthError::CalendarMonths);
    }
    core_duration(seconds(&duration).ok_or(LengthError::OutOfRange)?)
}

pub(crate) const fn core_seconds(duration: Duration) -> Decimal {
    Decimal::from_fixed_point::<NANOSECOND_DIGITS>(duration.as_nanos())
}

pub(crate) fn core_duration(seconds: Decimal) -> Result<Duration, LengthError> {
    let nanoseconds = seconds.fraction_at_scale::<NANOSECOND_DIGITS>().ok_or(LengthError::FinerThanNanosecond)?;
    let whole = u64::try_from(seconds.integer_part()).map_err(|_| LengthError::OutOfRange)?;
    let nanoseconds = u64::try_from(nanoseconds).map_err(|_| LengthError::OutOfRange)?;
    Duration::from_secs(whole)
        .checked_add(Duration::from_nanos(nanoseconds))
        .ok_or(LengthError::OutOfRange)
}

pub(crate) fn seconds(duration: &iso::Duration) -> Option<Decimal> {
    let sum = SecondsSum::ZERO
        .add(duration.get(Unit::Weeks), SECONDS_PER_WEEK)?
        .add(duration.get(Unit::Days), SECONDS_PER_DAY)?
        .add(duration.get(Unit::Hours), SECONDS_PER_HOUR)?
        .add(duration.get(Unit::Minutes), SECONDS_PER_MINUTE)?
        .add(duration.get(Unit::Seconds), 1)?;
    Decimal::from_integer(sum.whole).checked_add(sum.fraction)
}

struct SecondsSum {
    whole: u128,
    fraction: Decimal,
}

impl SecondsSum {
    const ZERO: SecondsSum = SecondsSum {
        whole: 0,
        fraction: Decimal::ZERO,
    };

    #[inline]
    fn add(self, quantity: Decimal, factor: u128) -> Option<SecondsSum> {
        if quantity.is_integer() {
            Some(SecondsSum {
                whole: quantity.integer_part().checked_mul(factor)?.checked_add(self.whole)?,
                ..self
            })
        } else {
            Some(SecondsSum {
                fraction: quantity.checked_mul_integer(factor)?.checked_add(self.fraction)?,
                ..self
            })
        }
    }
}

#[inline]
pub(crate) fn whole_seconds(quantity_of: impl Fn(Unit) -> Option<u128>) -> Option<u128> {
    let add = |total: u128, unit: Unit, factor: u128| match quantity_of(unit)? {
        0 => Some(total),
        quantity => quantity.checked_mul(factor)?.checked_add(total),
    };
    let total = add(0, Unit::Weeks, SECONDS_PER_WEEK)?;
    let total = add(total, Unit::Days, SECONDS_PER_DAY)?;
    let total = add(total, Unit::Hours, SECONDS_PER_HOUR)?;
    add(total, Unit::Minutes, SECONDS_PER_MINUTE)
}

pub(crate) struct DayTime {
    pub(crate) days: u128,
    pub(crate) hours: u128,
    pub(crate) minutes: u128,
    pub(crate) seconds: Decimal,
}

impl DayTime {
    pub(crate) const fn of(seconds: Decimal) -> DayTime {
        let whole = seconds.integer_part();
        DayTime {
            days: whole / SECONDS_PER_DAY,
            hours: whole % SECONDS_PER_DAY / SECONDS_PER_HOUR,
            minutes: whole % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
            seconds: seconds.rem_integer(SECONDS_PER_MINUTE),
        }
    }
}

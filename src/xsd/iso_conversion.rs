use crate::{
    decimal::Decimal,
    iso,
    sign::Sign,
    unit::{MONTHS_PER_YEAR, Unit},
    utc_without_leap_seconds::{self, DayTime},
    xsd::{
        day_time_duration::DayTimeDuration,
        duration::Duration,
        error::{FromIsoError, NegativeDuration, OutOfRange},
        year_month_duration::YearMonthDuration,
    },
};

const SECONDS_UNITS: [Unit; 5] = [Unit::Weeks, Unit::Days, Unit::Hours, Unit::Minutes, Unit::Seconds];

fn has_seconds(duration: &iso::Duration) -> bool {
    SECONDS_UNITS.iter().any(|&unit| !duration.get(unit).is_zero())
}

fn whole_months(duration: &iso::Duration) -> Result<u32, FromIsoError> {
    let months = duration.months_with_years().ok_or(OutOfRange::Months)?;
    if !months.is_integer() {
        return Err(FromIsoError::NotWholeMonths);
    }
    Ok(u32::try_from(months.integer_part()).map_err(|_| OutOfRange::Months)?)
}

fn canonical_components(months: u32, seconds: Decimal) -> iso::Duration {
    let months = u128::from(months);
    let DayTime { days, hours, minutes, seconds } = DayTime::of(seconds);
    iso::Duration::ZERO
        .with(Unit::Years, Decimal::from_integer(months / MONTHS_PER_YEAR))
        .with(Unit::Months, Decimal::from_integer(months % MONTHS_PER_YEAR))
        .with(Unit::Days, Decimal::from_integer(days))
        .with(Unit::Hours, Decimal::from_integer(hours))
        .with(Unit::Minutes, Decimal::from_integer(minutes))
        .with(Unit::Seconds, seconds)
}

impl TryFrom<iso::Duration> for Duration {
    type Error = FromIsoError;

    fn try_from(duration: iso::Duration) -> Result<Duration, FromIsoError> {
        let months = whole_months(&duration)?;
        let seconds = utc_without_leap_seconds::seconds(&duration).ok_or(OutOfRange::Seconds)?;
        Ok(Duration::new(Sign::Positive, months, seconds))
    }
}

impl TryFrom<iso::Duration> for DayTimeDuration {
    type Error = FromIsoError;

    fn try_from(duration: iso::Duration) -> Result<DayTimeDuration, FromIsoError> {
        if duration.has_months() {
            return Err(FromIsoError::NotDayTimeDuration);
        }
        let seconds = utc_without_leap_seconds::seconds(&duration).ok_or(OutOfRange::Seconds)?;
        Ok(DayTimeDuration::new(Sign::Positive, seconds))
    }
}

impl TryFrom<iso::Duration> for YearMonthDuration {
    type Error = FromIsoError;

    fn try_from(duration: iso::Duration) -> Result<YearMonthDuration, FromIsoError> {
        if has_seconds(&duration) {
            return Err(FromIsoError::NotYearMonthDuration);
        }
        Ok(YearMonthDuration::new(Sign::Positive, whole_months(&duration)?))
    }
}

impl TryFrom<Duration> for iso::Duration {
    type Error = NegativeDuration;

    fn try_from(duration: Duration) -> Result<iso::Duration, NegativeDuration> {
        match duration.sign() {
            Sign::Positive => Ok(canonical_components(duration.months(), duration.seconds())),
            Sign::Negative => Err(NegativeDuration),
        }
    }
}

impl TryFrom<DayTimeDuration> for iso::Duration {
    type Error = NegativeDuration;

    fn try_from(duration: DayTimeDuration) -> Result<iso::Duration, NegativeDuration> {
        iso::Duration::try_from(Duration::from(duration))
    }
}

impl TryFrom<YearMonthDuration> for iso::Duration {
    type Error = NegativeDuration;

    fn try_from(duration: YearMonthDuration) -> Result<iso::Duration, NegativeDuration> {
        iso::Duration::try_from(Duration::from(duration))
    }
}

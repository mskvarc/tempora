use crate::{
    decimal::Decimal,
    sign::Sign,
    text::{Canonical, CanonicalForm},
    unit::MONTHS_PER_YEAR,
    utc_without_leap_seconds::DayTime,
    xsd::{day_time_duration::DayTimeDuration, duration::Duration, year_month_duration::YearMonthDuration},
};
use core::fmt;

fn write_element(text: &mut Canonical, number: u128, designator: u8) -> fmt::Result {
    text.push_integer(number)?;
    text.push(designator)
}

fn write_start(text: &mut Canonical, sign: Sign) -> fmt::Result {
    match sign {
        Sign::Positive => text.push(b'P'),
        Sign::Negative => text.push_str("-P"),
    }
}

fn write_year_month(text: &mut Canonical, months: u32) -> fmt::Result {
    let months = u128::from(months);
    let (years, months) = (months / MONTHS_PER_YEAR, months % MONTHS_PER_YEAR);
    if years != 0 {
        write_element(text, years, b'Y')?;
    }
    if years == 0 || months != 0 {
        write_element(text, months, b'M')?;
    }
    Ok(())
}

fn write_day_time(text: &mut Canonical, seconds: Decimal) -> fmt::Result {
    if seconds.is_zero() {
        return text.push_str("T0S");
    }
    let DayTime { days, hours, minutes, seconds } = DayTime::of(seconds);
    if days != 0 {
        write_element(text, days, b'D')?;
    }
    if hours == 0 && minutes == 0 && seconds.is_zero() {
        return Ok(());
    }
    text.push(b'T')?;
    if hours != 0 {
        write_element(text, hours, b'H')?;
    }
    if minutes != 0 {
        write_element(text, minutes, b'M')?;
    }
    if !seconds.is_zero() {
        seconds.push_to(text)?;
        text.push(b'S')?;
    }
    Ok(())
}

impl CanonicalForm for Duration {
    fn write_canonical(&self, text: &mut Canonical) -> fmt::Result {
        write_start(text, self.sign())?;
        if self.months() != 0 {
            write_year_month(text, self.months())?;
        }
        if self.months() == 0 || !self.seconds().is_zero() {
            write_day_time(text, self.seconds())?;
        }
        Ok(())
    }
}

impl CanonicalForm for DayTimeDuration {
    fn write_canonical(&self, text: &mut Canonical) -> fmt::Result {
        write_start(text, self.sign())?;
        write_day_time(text, self.seconds())
    }
}

impl CanonicalForm for YearMonthDuration {
    fn write_canonical(&self, text: &mut Canonical) -> fmt::Result {
        write_start(text, self.sign())?;
        write_year_month(text, self.months())
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_canonical(f)
    }
}

impl fmt::Display for DayTimeDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_canonical(f)
    }
}

impl fmt::Display for YearMonthDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_canonical(f)
    }
}

use crate::{
    decimal::{Decimal, DecimalOutOfRange},
    lexical::Lexical,
    unit::{MONTHS_PER_YEAR, Unit},
    utc_without_leap_seconds,
    xsd::error::OutOfRange,
};

#[inline]
pub(super) fn lexical_months<V>(lexical: &Lexical<'_, V>) -> Result<u64, OutOfRange> {
    let years = integer(lexical, Unit::Years).ok_or(OutOfRange::Months)?;
    let months = integer(lexical, Unit::Months).ok_or(OutOfRange::Months)?;
    let total = years.checked_mul(MONTHS_PER_YEAR).and_then(|carried| carried.checked_add(months));
    total.and_then(|sum| u64::try_from(sum).ok()).ok_or(OutOfRange::Months)
}

#[inline]
pub(super) fn lexical_seconds<V>(lexical: &Lexical<'_, V>) -> Result<Decimal, OutOfRange> {
    let whole = utc_without_leap_seconds::whole_seconds(|unit| integer(lexical, unit)).ok_or(OutOfRange::Seconds)?;
    let Some(element) = lexical.element(Unit::Seconds) else {
        return Ok(Decimal::from_integer(whole));
    };
    let seconds = element.number().to_decimal().map_err(|DecimalOutOfRange| OutOfRange::Seconds)?;
    Decimal::from_integer(whole).checked_add(seconds).ok_or(OutOfRange::Seconds)
}

#[inline]
fn integer<V>(lexical: &Lexical<'_, V>, unit: Unit) -> Option<u128> {
    lexical.element(unit).map_or(Some(0), |element| element.number().integer().to_u128())
}

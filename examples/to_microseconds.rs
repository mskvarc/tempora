//! How do I store a duration as a whole number of microseconds?
//!
//! The seconds of a duration are a `Decimal`. It stores the digits as one integer, and how many of them come after the
//! full stop. If those are six or fewer, multiply by a power of ten and you have the exact microseconds.
//!
//! `core::time::Duration::as_micros` is shorter, but it cuts off what is finer than a microsecond and doesn't tell you.

use core::time::Duration;
use std::error::Error;
use tempora::{Decimal, DecimalOutOfRange, Sign, xsd::DayTimeDuration};

/// The microseconds of `duration`, or `None` if they aren't a whole number or don't fit.
fn to_microseconds(duration: DayTimeDuration) -> Option<i64> {
    let seconds = duration.seconds();
    let zeros = 6_u8.checked_sub(seconds.scale())?;
    let microseconds = seconds.mantissa().checked_mul(10_u128.pow(zeros.into()))?;
    let microseconds = i128::try_from(microseconds).ok()?;
    let signed = match duration.sign() {
        Sign::Positive => microseconds,
        Sign::Negative => -microseconds,
    };
    i64::try_from(signed).ok()
}

/// The duration that has this many `microseconds`.
fn from_microseconds(microseconds: i64) -> Result<DayTimeDuration, DecimalOutOfRange> {
    let sign = if microseconds < 0 { Sign::Negative } else { Sign::Positive };
    let seconds = Decimal::new(microseconds.unsigned_abs().into(), 6)?;
    Ok(DayTimeDuration::new(sign, seconds))
}

fn main() -> Result<(), Box<dyn Error>> {
    let duration: DayTimeDuration = "-P1DT0.000001S".parse()?;
    assert_eq!(to_microseconds(duration), Some(-86_400_000_001));
    assert_eq!(from_microseconds(-86_400_000_001)?, duration);

    assert_eq!(to_microseconds(from_microseconds(i64::MIN)?), Some(i64::MIN));

    let finer: DayTimeDuration = "PT0.0000015S".parse()?;
    assert_eq!(to_microseconds(finer), None);
    assert_eq!(Duration::try_from(finer)?.as_micros(), 1);

    println!("{}", from_microseconds(-86_400_000_001)?);
    Ok(())
}

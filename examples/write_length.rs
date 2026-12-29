//! How do I write a `core::time::Duration` as text, such as `PT1H30M`?
//!
//! `iso::Duration::from` doesn't split the seconds, so 90 minutes become `PT5400S`. That is correct but hard to read. A
//! `DayTimeDuration` splits them into days, hours, minutes and seconds.
//!
//! It writes 30 hours as `P1DT6H`, and that isn't the same for every reader. In ISO 8601 a day belongs to the calendar,
//! and it has 23 or 25 hours when the clocks change. If you mean 30 hours, build the text without days.

use core::time::Duration;
use std::error::Error;
use tempora::{Decimal, iso, xsd::DayTimeDuration};

/// `length` in hours, minutes and seconds, however many hours that is.
fn in_hours(length: Duration) -> Result<iso::Duration, Box<dyn Error>> {
    let seconds = length.as_secs();
    let rest = Duration::new(seconds % 60, length.subsec_nanos());
    let duration = iso::Duration::builder()
        .hours(Decimal::from(seconds / 3_600))
        .minutes(Decimal::from(seconds / 60 % 60))
        .seconds(Decimal::new(rest.as_nanos(), 9)?)
        .build()?;
    Ok(duration)
}

fn main() -> Result<(), Box<dyn Error>> {
    let meeting = Duration::from_secs(5_400);
    assert_eq!(iso::Duration::from(meeting).to_string(), "PT5400S");
    assert_eq!(DayTimeDuration::from(meeting).to_string(), "PT1H30M");

    let flight = Duration::from_millis(108_000_250);
    assert_eq!(DayTimeDuration::from(flight).to_string(), "P1DT6H0.25S");
    assert_eq!(in_hours(flight)?.to_string(), "PT30H0.25S");

    // As ISO 8601 durations, a day and 24 hours are different.
    assert_ne!("P1DT6H".parse::<iso::Duration>()?, "PT30H".parse()?);

    println!("{}", in_hours(flight)?);
    Ok(())
}

//! How do I add a duration to a date?
//!
//! `tempora` has no dates, so this needs a library such as `jiff`. Give it the text that `tempora` writes, and years
//! and months stay what they are.
//!
//! Don't turn the duration into days or seconds first. A month after 31 January is the end of February, and 30 days
//! after it is already March.

use jiff::{
    Span,
    civil::{DateTime, date},
};
use std::error::Error;
use tempora::iso;

/// The date and time that `duration` after `start` reaches.
fn after(start: DateTime, duration: &str) -> Result<DateTime, Box<dyn Error>> {
    let duration: iso::Duration = duration.parse()?;
    let span: Span = duration.to_string().parse()?;
    Ok(start.checked_add(span)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let start = date(2027, 1, 31).at(9, 0, 0, 0);
    assert_eq!(after(start, "P1M")?, date(2027, 2, 28).at(9, 0, 0, 0));
    assert_eq!(after(start, "P1Y1MT2H30M")?, date(2028, 2, 29).at(11, 30, 0, 0));

    // This is what a month of 30 days would give.
    assert_eq!(after(start, "P30D")?, date(2027, 3, 2).at(9, 0, 0, 0));

    // Half a month is a valid duration, but it isn't clear how many days that is. `jiff` refuses it.
    assert!("P0.5M".parse::<iso::Duration>().is_ok());
    assert!(after(start, "P0.5M").is_err());

    // `jiff` alone would also accept this text, which isn't valid in ISO 8601.
    assert!("p1m".parse::<Span>().is_ok());
    assert!(after(start, "p1m").is_err());

    println!("{}", after(start, "P1M")?);
    Ok(())
}

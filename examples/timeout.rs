//! How do I use a duration from a configuration file as a timeout?
//!
//! Timers take a `core::time::Duration`, which is a number of seconds. `utc_without_leap_seconds::length` gives you
//! one, with 24 hours for every day. It returns an error for years and months, because their length varies.
//!
//! The usual mistake is in the text. `P1M` is one month, and one minute is `PT1M`. If you count a month as 30 days
//! here, someone who meant a minute gets a timeout of 30 days.

use core::time::Duration;
use tempora::{
    iso::{self, ParseError},
    utc_without_leap_seconds::{LengthError, length},
};

/// The timeout in `text`, or a message for whoever wrote it.
fn timeout(text: &str) -> Result<Duration, String> {
    let duration: iso::Duration = text.parse().map_err(|error: ParseError| format!("`{text}` is {error}"))?;
    match length(duration) {
        Ok(Duration::ZERO) => Err(format!("`{text}` leaves no time at all")),
        Ok(timeout) => Ok(timeout),
        Err(LengthError::CalendarMonths) => Err(format!("`{text}` has years or months. A minute is `PT1M`")),
        Err(error) => Err(format!("`{text}` can't be used: {error}")),
    }
}

fn main() {
    assert_eq!(timeout("PT1M"), Ok(Duration::from_secs(60)));
    assert_eq!(timeout("PT2,5S"), Ok(Duration::from_millis(2_500)));
    assert_eq!(timeout("P1DT12H"), Ok(Duration::from_secs(129_600)));

    assert_eq!(timeout("P1M"), Err("`P1M` has years or months. A minute is `PT1M`".to_owned()));
    assert_eq!(timeout("PT0S"), Err("`PT0S` leaves no time at all".to_owned()));

    for text in ["PT1M", "P1M", "1m", "PT0.0000000001S"] {
        match timeout(text) {
            Ok(timeout) => println!("{text}: {timeout:?}"),
            Err(message) => println!("{message}"),
        }
    }
}

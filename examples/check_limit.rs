//! How do I check that a duration isn't longer than a limit?
//!
//! A month can be shorter or longer than 30 days, so the XSD durations `P1M` and `P30D` can't be compared. `<`, `<=`,
//! `>` and `>=` are all false for them. Test for what you allow, with `value <= limit`. A test for what you refuse,
//! with `value > limit`, lets `P1M` through.
//!
//! If your values have no years or months, read them as a `DayTimeDuration`. Any two of those can be compared, so you
//! can also sort them.

use tempora::xsd::{DayTimeDuration, Duration, ParseError};

/// Whether `value` is certainly within `limit`. It isn't if XSD can't compare the two.
fn within(value: Duration, limit: Duration) -> bool {
    value <= limit
}

fn main() -> Result<(), ParseError> {
    let limit: Duration = "P30D".parse()?;
    assert!(within("P29DT23H".parse()?, limit));
    assert!(within("PT720H".parse()?, limit));
    assert!(!within("P31D".parse()?, limit));

    // A month can have 31 days, so it isn't allowed.
    let month: Duration = "P1M".parse()?;
    assert!(!within(month, limit));
    assert_eq!(month.partial_cmp(&limit), None);

    // No month is longer than 31 days, but XSD can't compare these two either. Months need a limit of 32 days.
    assert!(!within(month, "P31D".parse()?));
    assert!(within(month, "P32D".parse()?));

    // The other test doesn't refuse the month.
    let refused = month > limit;
    assert!(!refused);

    // Every negative duration is below the limit too.
    assert!(within("-P1Y".parse()?, limit));

    let mut lengths: Vec<DayTimeDuration> = ["P1D", "PT90M", "PT24H1S", "-PT1S"].into_iter().map(str::parse).collect::<Result<_, _>>()?;
    lengths.sort();
    let sorted: Vec<String> = lengths.iter().map(ToString::to_string).collect();
    assert_eq!(sorted, ["-PT1S", "PT1H30M", "P1D", "P1DT1S"]);
    println!("{sorted:?}");
    Ok(())
}

//! How do I read durations from JSON?
//!
//! With the `serde` feature, a field can have one of the duration types. Take the type of the standard that your format
//! names. An `iso::Duration` can have weeks but no minus sign, and an `xsd::Duration` can have a minus sign but no
//! weeks.
//!
//! Neither type remembers the text that it read. An `iso::Duration` keeps the units, so `PT36H` stays `PT36H`. An XSD
//! type counts in months and seconds, so it writes `P1DT12H`. Keep the text yourself if it has to come back unchanged.
//!
//! A field of type `core::time::Duration` can't read any of this. Serde expects an object with `secs` and `nanos`
//! there.

use core::time;
use serde::{Deserialize, Serialize};
use tempora::{iso, xsd};

#[derive(Deserialize, Serialize)]
struct Job {
    /// The time between two runs.
    every: iso::Duration,
    /// How far the clock may be off, in either direction.
    offset: Option<xsd::DayTimeDuration>,
}

fn main() -> Result<(), serde_json::Error> {
    let job: Job = serde_json::from_str(r#"{"every": "PT36H", "offset": "-PT90S"}"#)?;
    assert_eq!(serde_json::to_string(&job)?, r#"{"every":"PT36H","offset":"-PT1M30S"}"#);

    let weekly: Job = serde_json::from_str(r#"{"every": "P1W"}"#)?;
    assert!(weekly.offset.is_none());

    // The error has the position in the duration, and then the one in the JSON.
    let error = serde_json::from_str::<Job>(r#"{"every": "-P1D"}"#).err().map(|error| error.to_string());
    assert_eq!(
        error.as_deref(),
        Some("not an ISO 8601 duration: expected the duration designator P at position 0 at line 1 column 16")
    );

    assert!(serde_json::from_str::<time::Duration>(r#""PT36H""#).is_err());
    println!("{}", serde_json::to_string(&job)?);
    Ok(())
}

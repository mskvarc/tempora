use core::iter;
use pretty_assertions::assert_eq;
use tempora::{Unit, iso, xsd};

const HOURS: [&str; 6] = ["1", "9", "10", "23", "24", "2562047"];

const FRACTIONS: [&str; 4] = [".5", ".05", ".123456789", ".000000001"];

fn seconds() -> Vec<String> {
    let whole = (1..60).flat_map(|second| iter::once(format!("{second}S")).chain(FRACTIONS.map(|fraction| format!("{second}{fraction}S"))));
    whole.chain(FRACTIONS.map(|fraction| format!("0{fraction}S"))).collect()
}

fn minutes(seconds: &[String]) -> Vec<String> {
    (1..60)
        .flat_map(|minute| iter::once(format!("{minute}M")).chain(seconds.iter().map(move |second| format!("{minute}M{second}"))))
        .collect()
}

fn durations() -> Vec<String> {
    let seconds = seconds();
    let minutes = minutes(&seconds);
    let alone = String::new();
    let after_hours: Vec<&String> = iter::once(&alone).chain(&minutes).chain(&seconds).collect();
    let hours = HOURS.iter().flat_map(|hour| after_hours.iter().map(move |rest| format!("{hour}H{rest}")));
    let times: Vec<String> = hours.chain(minutes.iter().cloned()).chain(seconds.iter().cloned()).collect();
    let signed = times.iter().flat_map(|time| [format!("PT{time}"), format!("-PT{time}")]);
    iter::once("PT0S".to_owned()).chain(signed).collect()
}

#[test]
fn every_draft_duration_reads_and_writes_back() {
    let texts = durations();
    assert_eq!(texts.len(), 251_999);
    for text in &texts {
        let lexical = xsd::Duration::parse_lexical(text).unwrap_or_else(|error| panic!("{text} is not an xsd:duration: {error}"));
        let hours = lexical
            .element(Unit::Hours)
            .and_then(|element| element.number().integer().to_u128())
            .unwrap_or(0);
        let value: xsd::Duration = text.parse().unwrap_or_else(|error| panic!("{text}: {error}"));
        if hours < 24 {
            assert_eq!(&value.to_string(), text);
        } else {
            assert_eq!(value.to_string().parse::<xsd::Duration>(), Ok(value), "{text}");
        }
        if !text.starts_with('-') {
            let value: iso::Duration = text.parse().unwrap_or_else(|error| panic!("{text} is not an iso duration: {error}"));
            assert_eq!(&value.to_string(), text);
        }
    }
}

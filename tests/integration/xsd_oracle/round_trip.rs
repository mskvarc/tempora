use crate::{
    support::{
        assert_fixed_point,
        assert_position,
        assert_rebuilt,
        decimal,
        random::{Rng, random_text},
    },
    xsd_oracle::Datatype,
};
use core::{
    fmt::{Debug, Display},
    str::FromStr,
};
use pretty_assertions::assert_eq;
use tempora::{
    Sign,
    Unit,
    iso,
    xsd::{DayTimeDuration, Duration, FromIsoError, OutOfRange, ParseError, YearMonthDuration},
};

fn assert_value_round_trip<V: FromStr<Err = ParseError> + Display + PartialEq + Debug>(text: &str, value: Result<V, ParseError>) {
    match value {
        Ok(value) => assert_fixed_point(text, &value),
        Err(ParseError::OutOfRange(OutOfRange::Months | OutOfRange::Seconds)) => {}
        Err(error @ ParseError::Syntax(_)) => panic!("{text} reads lexically but not as a value: {error}"),
    }
}

fn assert_round_trip(datatype: Datatype, text: &str) {
    match datatype {
        Datatype::Duration => {
            if let Ok(lexical) = Duration::parse_lexical(text) {
                assert_rebuilt(text, &lexical);
                assert_value_round_trip(text, Duration::try_from(lexical));
            }
        }
        Datatype::DayTimeDuration => {
            if let Ok(lexical) = DayTimeDuration::parse_lexical(text) {
                assert_rebuilt(text, &lexical);
                assert_value_round_trip(text, DayTimeDuration::try_from(lexical));
            }
        }
        Datatype::YearMonthDuration => {
            if let Ok(lexical) = YearMonthDuration::parse_lexical(text) {
                assert_rebuilt(text, &lexical);
                assert_value_round_trip(text, YearMonthDuration::try_from(lexical));
            }
        }
    }
}

#[test]
fn accepted_inputs_round_trip() {
    for datatype in Datatype::ALL {
        let inputs = datatype.inputs();
        assert!(inputs.iter().any(|text| datatype.accepts(text)), "{datatype:?} accepts no input");
        for text in &inputs {
            assert_round_trip(datatype, text);
        }
    }
}

#[test]
fn values_round_trip_across_the_range() {
    let texts = [
        format!("-P{}M", u64::MAX),
        format!("PT{}S", u128::MAX),
        format!("-PT0.{}1S", "0".repeat(37)),
        format!("P{}DT0.5S", u128::MAX / 864_000),
        "-P0Y0M0DT0H0M0.000S".to_owned(),
    ];
    for text in &texts {
        assert!(text.parse::<Duration>().is_ok(), "{text}");
        assert_round_trip(Datatype::Duration, text);
    }
    for text in &texts[1..4] {
        assert!(text.parse::<DayTimeDuration>().is_ok(), "{text}");
        assert_round_trip(Datatype::DayTimeDuration, text);
    }
}

// The canonical mapping of XSD 1.1 Part 2 E.2, over seconds in units of 10^-9.
fn canonical_text(sign: Sign, months: u64, nanoseconds: u128) -> String {
    let field = |number: u128, designator: &str| if number == 0 { String::new() } else { format!("{number}{designator}") };
    let year_month = format!("{}{}", field(u128::from(months / 12), "Y"), field(u128::from(months % 12), "M"));
    let (whole, fraction) = (nanoseconds / 1_000_000_000, nanoseconds % 1_000_000_000);
    let second = match (whole % 60, fraction) {
        (second, 0) => field(second, "S"),
        (second, _) => format!("{second}.{}S", format!("{fraction:09}").trim_end_matches('0')),
    };
    let time = format!("{}{}{second}", field(whole % 86_400 / 3_600, "H"), field(whole % 3_600 / 60, "M"));
    let day_time = match (nanoseconds, time.as_str()) {
        (0, _) if months != 0 => String::new(),
        (0, _) => "T0S".to_owned(),
        (_, "") => field(whole / 86_400, "D"),
        (_, time) => format!("{}T{time}", field(whole / 86_400, "D")),
    };
    let minus = if sign == Sign::Negative && (months, nanoseconds) != (0, 0) { "-" } else { "" };
    format!("{minus}P{year_month}{day_time}")
}

#[test]
fn random_values_write_the_canonical_form_and_read_back() {
    let mut rng = Rng(0x6a09_e667_f3bc_c908);
    for _ in 0..20_000 {
        let sign = rng.sign();
        let months = rng.magnitude();
        let nanoseconds = u128::from(rng.magnitude()) * [1, 1_000_000_000, 60_000_000_000, 3_600_000_000_000, 86_400_000_000_000][rng.below(5)];
        let value = Duration::new(sign, months, decimal(nanoseconds, 9));
        let written = value.to_string();
        assert_eq!(written, canonical_text(sign, months, nanoseconds));
        assert_eq!(written.parse::<Duration>(), Ok(value), "{written}");
        let day_time = DayTimeDuration::new(sign, value.seconds());
        assert_eq!(day_time.to_string(), canonical_text(sign, 0, nanoseconds));
        assert_eq!(day_time.to_string().parse::<DayTimeDuration>(), Ok(day_time), "{day_time}");
        let year_month = YearMonthDuration::new(sign, months);
        let expected = if months == 0 { "P0M".to_owned() } else { canonical_text(sign, months, 0) };
        assert_eq!(year_month.to_string(), expected);
        assert_eq!(expected.parse::<YearMonthDuration>(), Ok(year_month), "{expected}");
    }
}

#[test]
fn random_text_never_panics() {
    let mut rng = Rng(0x510e_527f_ade6_82d1);
    let mut accepted = 0;
    for _ in 0..100_000 {
        let text = random_text(&mut rng);
        if let Ok(value) = text.parse::<Duration>() {
            accepted += 1;
            assert_eq!(value.to_string().parse::<Duration>().ok(), Some(value), "{text:?}");
            assert_eq!(iso::Duration::try_from(value).is_ok(), value.sign() == Sign::Positive, "{text:?}");
            assert_eq!(DayTimeDuration::try_from(value).is_ok(), value.months() == 0, "{text:?}");
            assert_eq!(YearMonthDuration::try_from(value).is_ok(), value.seconds().is_zero(), "{text:?}");
            assert!(value.partial_cmp(&Duration::ZERO).is_some(), "{text:?}");
        }
        if let Ok(value) = text.parse::<iso::Duration>() {
            match Duration::try_from(value) {
                Ok(converted) => assert_eq!(converted.sign(), Sign::Positive, "{text:?}"),
                Err(FromIsoError::NotWholeMonths) => {
                    let fraction = !value.get(Unit::Years).is_integer() || !value.get(Unit::Months).is_integer();
                    assert!(fraction, "{text:?} has whole years and months");
                }
                Err(FromIsoError::OutOfRange(OutOfRange::Months | OutOfRange::Seconds)) => {}
                Err(error) => panic!("{text:?}: an error this test does not know: {error:?}"),
            }
        }
        if let Ok(value) = text.parse::<DayTimeDuration>() {
            assert_eq!(text.parse::<Duration>(), Ok(Duration::from(value)), "{text:?}");
        }
        if let Ok(value) = text.parse::<YearMonthDuration>() {
            assert_eq!(text.parse::<Duration>(), Ok(Duration::from(value)), "{text:?}");
        }
        for datatype in Datatype::ALL {
            assert_position(&text, |text| datatype.parse(text));
        }
    }
    assert!(accepted > 0);
}

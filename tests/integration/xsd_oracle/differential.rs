use crate::{
    support::{decimal, random::Rng},
    xsd_oracle::Datatype,
};
use core::{fmt::Debug, str::FromStr};
use pretty_assertions::assert_eq;
use tempora::{
    Decimal,
    Sign,
    Unit,
    lexical::Lexical,
    xsd::{DayTimeDuration, Duration, YearMonthDuration},
};
use xsd_rs::lexical as xsd_rs_lexical;

type Parts<'a> = (bool, Vec<Option<&'a str>>);

fn parts<'a, V>(lexical: &Lexical<'a, V>, units: &[Unit]) -> Parts<'a> {
    let numbers = units
        .iter()
        .map(|&unit| lexical.element(unit).map(|element| element.number().as_str()))
        .collect();
    (lexical.sign() == Sign::Negative, numbers)
}

fn held_by_xsd_rs<V>(lexical: &Lexical<'_, V>, seconds: Decimal) -> bool {
    let digits_written = lexical.element(Unit::Seconds).is_none_or(|element| {
        let number = element.number();
        !number.integer().is_empty() && number.fraction().is_none_or(|(_, digits)| !digits.is_empty())
    });
    digits_written && seconds.integer_part() <= u128::from(u32::MAX) && seconds.scale() <= 9
}

fn xsd_rs_text(ours: &str, zero: bool, sign: Sign) -> String {
    if zero {
        return if sign == Sign::Negative { "-P" } else { "P" }.to_owned();
    }
    let Some(body) = ours.strip_suffix('S') else {
        return ours.to_owned();
    };
    let start = body
        .rfind(|character: char| !character.is_ascii_digit() && character != '.')
        .map_or(0, |index| index + 1);
    if body[start..].starts_with("0.") {
        format!("{}{}S", &body[..start], &body[start + 1..])
    } else {
        ours.to_owned()
    }
}

fn assert_canonical<V: FromStr<Err: Debug> + ToString>(text: &str, ours: &str, zero: bool, sign: Sign) {
    let theirs = text
        .parse::<V>()
        .unwrap_or_else(|error| panic!("0.11.0 refuses {text:?}: {error:?}"))
        .to_string();
    assert_eq!(theirs, xsd_rs_text(ours, zero, sign), "{text:?}");
}

fn compare(datatype: Datatype, text: &str) -> bool {
    match datatype {
        Datatype::Duration => {
            let theirs = xsd_rs_lexical::Duration::new(text);
            let Ok(lexical) = Duration::parse_lexical(text) else {
                assert!(theirs.is_err(), "0.11.0 reads {text:?} as a duration");
                return false;
            };
            let theirs = theirs.unwrap_or_else(|_| panic!("0.11.0 refuses {text:?} as a duration")).parts();
            let expected = (
                theirs.is_negative,
                vec![theirs.year, theirs.month, theirs.day, theirs.hour, theirs.minute, theirs.second],
            );
            let units = [Unit::Years, Unit::Months, Unit::Days, Unit::Hours, Unit::Minutes, Unit::Seconds];
            assert_eq!(parts(&lexical, &units), expected, "{text:?}");
            let sign = lexical.sign();
            let Ok(value) = Duration::try_from(lexical) else { return false };
            if !held_by_xsd_rs(&lexical, value.seconds()) {
                return false;
            }
            assert_canonical::<xsd_rs::Duration>(text, &value.to_string(), value.is_zero(), sign);
        }
        Datatype::DayTimeDuration => {
            let theirs = xsd_rs_lexical::DayTimeDuration::new(text);
            let Ok(lexical) = DayTimeDuration::parse_lexical(text) else {
                assert!(theirs.is_err(), "0.11.0 reads {text:?} as a dayTimeDuration");
                return false;
            };
            let theirs = theirs.unwrap_or_else(|_| panic!("0.11.0 refuses {text:?} as a dayTimeDuration")).parts();
            let expected = (theirs.is_negative, vec![theirs.day, theirs.hour, theirs.minute, theirs.second]);
            assert_eq!(parts(&lexical, &[Unit::Days, Unit::Hours, Unit::Minutes, Unit::Seconds]), expected, "{text:?}");
            let sign = lexical.sign();
            let Ok(value) = DayTimeDuration::try_from(lexical) else { return false };
            if !held_by_xsd_rs(&lexical, value.seconds()) {
                return false;
            }
            assert_canonical::<xsd_rs::DayTimeDuration>(text, &value.to_string(), value.is_zero(), sign);
        }
        Datatype::YearMonthDuration => {
            let theirs = xsd_rs_lexical::YearMonthDuration::new(text);
            let Ok(lexical) = YearMonthDuration::parse_lexical(text) else {
                assert!(theirs.is_err(), "0.11.0 reads {text:?} as a yearMonthDuration");
                return false;
            };
            let theirs = theirs.unwrap_or_else(|_| panic!("0.11.0 refuses {text:?} as a yearMonthDuration")).parts();
            let expected = (theirs.is_negative, vec![theirs.year, theirs.month]);
            assert_eq!(parts(&lexical, &[Unit::Years, Unit::Months]), expected, "{text:?}");
            let sign = lexical.sign();
            let Ok(value) = YearMonthDuration::try_from(lexical) else { return false };
            assert_canonical::<xsd_rs::YearMonthDuration>(text, &value.to_string(), value.is_zero(), sign);
        }
    }
    true
}

#[test]
fn inputs_read_and_write_alike() {
    for datatype in Datatype::ALL {
        let compared = datatype.inputs().iter().filter(|text| compare(datatype, text)).count();
        assert!(compared > 1_000, "{datatype:?}: only {compared} values compared");
    }
}

fn random_value_held_by_xsd_rs(rng: &mut Rng) -> Duration {
    let sign = rng.sign();
    let mut draw = |zero_one_in: usize, bound: u64| -> u64 {
        if rng.below(zero_one_in) == 0 {
            0
        } else {
            u64::try_from(rng.below(usize::try_from(bound).unwrap())).unwrap()
        }
    };
    let months = u32::try_from(draw(3, u64::from(u32::MAX) + 1)).unwrap();
    let whole = draw(4, u64::from(u32::MAX) + 1);
    let nanoseconds = draw(2, 1_000_000_000);
    let seconds = decimal(u128::from(whole) * 1_000_000_000 + u128::from(nanoseconds), 9);
    Duration::new(sign, months, seconds)
}

#[test]
fn value_corpus_writes_alike() {
    let mut rng = Rng(0x6a09_e667_f3bc_c908);
    for _ in 0..2_000 {
        let value = random_value_held_by_xsd_rs(&mut rng);
        let day_time = DayTimeDuration::new(value.sign(), value.seconds());
        let year_month = YearMonthDuration::new(value.sign(), value.months());
        let texts = [value.to_string(), day_time.to_string(), year_month.to_string()];
        assert_eq!(texts[0].parse::<Duration>().ok(), Some(value), "{}", texts[0]);
        assert_eq!(texts[1].parse::<DayTimeDuration>().ok(), Some(day_time), "{}", texts[1]);
        assert_eq!(texts[2].parse::<YearMonthDuration>().ok(), Some(year_month), "{}", texts[2]);
        assert_canonical::<xsd_rs::Duration>(&texts[0], &texts[0], value.is_zero(), value.sign());
        assert_canonical::<xsd_rs::DayTimeDuration>(&texts[1], &texts[1], day_time.is_zero(), day_time.sign());
        assert_canonical::<xsd_rs::YearMonthDuration>(&texts[2], &texts[2], year_month.is_zero(), year_month.sign());
    }
}

use crate::{
    support::{assert_language, assert_position, decimal},
    xsd_oracle::{Datatype, FIELDS_IN_ORDER},
};
use pretty_assertions::assert_eq;
use regex::Regex;
use tempora::{Decimal, Sign};

#[test]
fn profiles_match_the_expressions_of_the_standard() {
    for datatype in Datatype::ALL {
        assert_language(|text| datatype.accepts(text), datatype.patterns(), &datatype.inputs());
    }
}

// The lexical mapping of XSD 1.1 Part 2 E.2, over the fields that the expression finds.
fn mapped(fields: &Regex, text: &str) -> (Sign, u64, Decimal) {
    let captures = fields.captures(text).unwrap();
    let digits = |group: usize| captures.get(group).map_or("0", |field| &field.as_str()[..field.len() - 1]);
    let [years, months, days, hours, minutes] = [1, 2, 3, 5, 6].map(|group| digits(group).parse::<u128>().unwrap());
    let (second, fraction) = digits(7).split_once('.').unwrap_or((digits(7), ""));
    let whole = 86_400 * days + 3_600 * hours + 60 * minutes + second.parse::<u128>().unwrap();
    let fraction_digits = u8::try_from(fraction.len()).unwrap();
    let fraction_value: u128 = format!("0{fraction}").parse().unwrap();
    let seconds = decimal(whole * 10_u128.pow(u32::from(fraction_digits)) + fraction_value, fraction_digits);
    let months = u64::try_from(12 * years + months).unwrap();
    let zero = months == 0 && seconds.is_zero();
    let sign = if text.starts_with('-') && !zero { Sign::Negative } else { Sign::Positive };
    (sign, months, seconds)
}

#[test]
fn values_are_those_of_the_lexical_mapping() {
    let fields = Regex::new(&format!(r"\A{FIELDS_IN_ORDER}\z")).unwrap();
    for datatype in Datatype::ALL {
        let accepted: Vec<String> = datatype.inputs().into_iter().filter(|text| datatype.accepts(text)).collect();
        assert!(accepted.len() > 1_000, "{datatype:?}: only {} texts are accepted", accepted.len());
        for text in &accepted {
            assert_eq!(datatype.value(text), Ok(mapped(&fields, text)), "{text}");
        }
    }
}

#[test]
fn positions_mark_the_longest_beginning() {
    for datatype in Datatype::ALL {
        for text in &datatype.inputs() {
            assert_position(text, |text| datatype.parse(text));
        }
    }
}

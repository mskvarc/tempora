use crate::support::{Written, hash, written};
use pretty_assertions::assert_eq;
use tempora::{
    Sign,
    Unit,
    iso,
    lexical::{DecimalSign, Profile},
};

fn elements(text: &str) -> Vec<Written<'_>> {
    let lexical = iso::Duration::parse_lexical(text).unwrap_or_else(|error| panic!("{text} is refused: {error}"));
    assert_eq!(lexical.text(), text);
    let (sign, elements) = written(&lexical);
    assert_eq!(sign, Sign::Positive);
    elements
}

macro_rules! accepted {
    ($($name:ident: $text:expr => [$(($unit:ident, $integer:expr $(, $sign:ident, $fraction:expr)?)),* $(,)?];)*) => {
        $(
            #[test]
            fn $name() {
                let expected: Vec<Written<'_>> = vec![$((Unit::$unit, $integer, accepted!(@fraction $($sign, $fraction)?))),*];
                assert_eq!(elements($text), expected);
            }
        )*
    };
    (@fraction) => { None };
    (@fraction $sign:ident, $fraction:expr) => { Some((DecimalSign::$sign, $fraction)) };
}

accepted! {
    every_unit_but_weeks: "P3Y6M4DT12H30M5S" => [(Years, "3"), (Months, "6"), (Days, "4"), (Hours, "12"), (Minutes, "30"), (Seconds, "5")];
    seconds_with_a_comma: "PT0,5S" => [(Seconds, "0", Comma, "5")];
    weeks_with_a_full_stop: "P1.5W" => [(Weeks, "1", FullStop, "5")];
    fraction_of_a_year: "P0.5Y" => [(Years, "0", FullStop, "5")];
    fraction_of_a_month: "P1.5M" => [(Months, "1", FullStop, "5")];
    fraction_of_a_minute: "PT1.5M" => [(Minutes, "1", FullStop, "5")];
    fraction_on_the_last_time_element: "PT1H0.5M" => [(Hours, "1"), (Minutes, "0", FullStop, "5")];
    fraction_on_hours_after_days: "P1DT1.5H" => [(Days, "1"), (Hours, "1", FullStop, "5")];
    leading_zero_kept: "P01D" => [(Days, "01")];
    zero_days: "P0D" => [(Days, "0")];
    zero_seconds: "PT0S" => [(Seconds, "0")];
    days_past_f32_precision: "P16777217D" => [(Days, "16777217")];
    seventeen_fraction_digits: "PT1.23456789123456789S" => [(Seconds, "1", FullStop, "23456789123456789")];
    years_beyond_any_value: "P99999999999999999999999999999999999999999Y" => [(Years, "99999999999999999999999999999999999999999")];
    hours_past_a_day: "PT36H" => [(Hours, "36")];
    trailing_fraction_zeros_kept: "PT1.0000000000S" => [(Seconds, "1", FullStop, "0000000000")];
}

#[test]
fn absent_units_have_no_element() {
    let lexical = iso::Duration::parse_lexical("PT0,5S").unwrap();
    for unit in Unit::ALL {
        assert_eq!(lexical.element(unit).is_some(), unit == Unit::Seconds, "{unit}");
    }
}

#[test]
fn lexical_forms_are_equal_when_their_texts_are() {
    let read = |text| iso::Duration::parse_lexical(text).unwrap();
    assert_eq!(read("P1DT0,5S"), read("P1DT0,5S"));
    assert_eq!(hash(&read("P1DT0,5S")), hash(&read("P1DT0,5S")));
    assert_ne!(read("PT0,5S"), read("PT0.5S"));
}

macro_rules! refused {
    ($($name:ident: $text:expr => $position:expr, $expected:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let error = iso::Duration::parse_lexical($text).unwrap_err();
                let expected = error.expected().to_string();
                assert_eq!((error.profile(), error.position(), expected.as_str()), (Profile::Iso8601, $position, $expected));
            }
        )*
    };
}

refused! {
    empty: "" => 0, "the duration designator P";
    designator_alone: "P" => 1, "a digit or the time designator T";
    time_designator_alone: "PT" => 2, "a digit";
    time_designator_last: "P1DT" => 4, "a digit";
    no_duration_designator: "1D" => 0, "the duration designator P";
    lowercase_duration_designator: "p1D" => 0, "the duration designator P";
    lowercase_designator: "P1d" => 2, "a digit, a comma, a full stop or a designator (Y, M, W or D)";
    minus_before_a_number: "PT-5S" => 2, "a digit";
    plus_before_a_number: "P+1D" => 1, "a digit or the time designator T";
    leading_minus: "-P1D" => 0, "the duration designator P";
    exponent: "P1e3D" => 2, "a digit, a comma, a full stop or a designator (Y, M, W or D)";
    infinity: "PTinfS" => 2, "a digit";
    no_digit_before_the_full_stop: "PT.5S" => 2, "a digit";
    no_digit_after_the_full_stop: "PT5.S" => 4, "a digit";
    no_digit_before_the_comma: "PT,5S" => 2, "a digit";
    element_after_a_fraction_of_days: "P1.5DT2H" => 5, "the end of the duration";
    element_after_a_fraction_of_hours: "PT1.5H30M" => 6, "the end of the duration";
    element_after_a_fraction_of_years: "P0.5Y1M" => 5, "the end of the duration";
    element_after_a_fraction_of_months: "P1.5M2D" => 5, "the end of the duration";
    days_after_weeks: "P1W2D" => 3, "the end of the duration";
    time_after_weeks: "P1WT1H" => 3, "the end of the duration";
    months_after_days: "P1D1M" => 3, "the time designator T or the end of the duration";
    minutes_after_seconds: "PT1S1M" => 4, "the end of the duration";
    hours_without_the_time_designator: "P1H" => 2, "a digit, a comma, a full stop or a designator (Y, M, W or D)";
    days_after_the_time_designator: "PT1D" => 3, "a digit, a comma, a full stop or a designator (H, M or S)";
    years_twice: "P1Y1Y" => 4, "a digit, a comma, a full stop or a designator (M or D)";
    alternative_format: "P0001-02-03T04:05:06" => 5, "a digit, a comma, a full stop or a designator (Y, M, W or D)";
    leading_space: " P1D" => 0, "the duration designator P";
    trailing_space: "P1D " => 3, "the time designator T or the end of the duration";
    trailing_non_ascii: "P1Dé" => 3, "the time designator T or the end of the duration";
}

#[test]
fn debug_writes_the_text() {
    assert_eq!(format!("{:?}", iso::Duration::parse_lexical("P1DT0,5S").unwrap()), r#"Lexical("P1DT0,5S")"#);
    let number = iso::Duration::parse_lexical("PT0,5S").unwrap().element(Unit::Seconds).unwrap().number();
    assert_eq!(format!("{number:?}"), r#"Number("0,5")"#);
}

#[test]
fn debug_lists_what_was_expected_as_tokens() {
    let error = iso::Duration::parse_lexical("P").unwrap_err();
    assert_eq!(format!("{:?}", error.expected()), "{Digit, TimeDesignator}");
    assert_eq!(
        format!("{error:?}"),
        "SyntaxError { profile: Iso8601, position: 1, expected: {Digit, TimeDesignator} }"
    );
    let error = iso::Duration::parse_lexical("P1Y1W").unwrap_err();
    assert_eq!(
        format!("{:?}", error.expected()),
        "{Digit, DecimalSign(Comma), DecimalSign(FullStop), Designator(Months), Designator(Days)}"
    );
}

#[test]
fn syntax_error_messages_name_what_was_expected() {
    let messages = [
        iso::Duration::parse_lexical("P1W2D").unwrap_err().to_string(),
        iso::Duration::parse_lexical("P1D1M").unwrap_err().to_string(),
        iso::Duration::parse_lexical("P").unwrap_err().to_string(),
        iso::Duration::parse_lexical("P1M1Y").unwrap_err().to_string(),
    ];
    assert_eq!(
        messages,
        [
            "not an ISO 8601 duration: expected the end of the duration at position 3",
            "not an ISO 8601 duration: expected the time designator T or the end of the duration at position 3",
            "not an ISO 8601 duration: expected a digit or the time designator T at position 1",
            "not an ISO 8601 duration: expected a digit, a comma, a full stop or the designator D at position 4",
        ]
    );
}

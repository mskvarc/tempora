use crate::support::{Written, written};
use pretty_assertions::assert_eq;
use tempora::{
    Sign,
    Unit,
    lexical::{DecimalSign, Profile},
    xsd,
};

macro_rules! accepted {
    ($($name:ident: $parse:path, $text:expr => $sign:ident [$(($unit:ident, $integer:expr $(, $fraction:expr)?)),* $(,)?];)*) => {
        $(
            #[test]
            fn $name() {
                let lexical = $parse($text).unwrap_or_else(|error| panic!("{} is refused: {error}", $text));
                assert_eq!(lexical.text(), $text);
                let expected: Vec<Written<'_>> = vec![$((Unit::$unit, $integer, accepted!(@fraction $($fraction)?))),*];
                assert_eq!(written(&lexical), (Sign::$sign, expected));
            }
        )*
    };
    (@fraction) => { None };
    (@fraction $fraction:expr) => { Some((DecimalSign::FullStop, $fraction)) };
}

accepted! {
    duration_years: xsd::Duration::parse_lexical, "P1Y" => Positive [(Years, "1")];
    duration_every_unit_negative: xsd::Duration::parse_lexical, "-P1Y2M3DT4H5M6.5S" => Negative [(Years, "1"), (Months, "2"), (Days, "3"), (Hours, "4"), (Minutes, "5"), (Seconds, "6", "5")];
    duration_zero_days: xsd::Duration::parse_lexical, "P0D" => Positive [(Days, "0")];
    duration_negative_zero: xsd::Duration::parse_lexical, "-PT0S" => Negative [(Seconds, "0")];
    duration_months_and_seconds: xsd::Duration::parse_lexical, "P1MT1S" => Positive [(Months, "1"), (Seconds, "1")];
    duration_hours_and_seconds: xsd::Duration::parse_lexical, "PT1H1S" => Positive [(Hours, "1"), (Seconds, "1")];
    duration_twelve_months: xsd::Duration::parse_lexical, "P9Y12M" => Positive [(Years, "9"), (Months, "12")];
    duration_carries_kept: xsd::Duration::parse_lexical, "-P9Y12M1DT24H01M1.0001S" => Negative [(Years, "9"), (Months, "12"), (Days, "1"), (Hours, "24"), (Minutes, "01"), (Seconds, "1", "0001")];
    day_time_days: xsd::DayTimeDuration::parse_lexical, "P1D" => Positive [(Days, "1")];
    day_time_hours: xsd::DayTimeDuration::parse_lexical, "PT1H" => Positive [(Hours, "1")];
    day_time_every_unit_negative: xsd::DayTimeDuration::parse_lexical, "-P1DT2H3M4.5S" => Negative [(Days, "1"), (Hours, "2"), (Minutes, "3"), (Seconds, "4", "5")];
    year_month_years: xsd::YearMonthDuration::parse_lexical, "P1Y" => Positive [(Years, "1")];
    year_month_years_and_months: xsd::YearMonthDuration::parse_lexical, "P1Y2M" => Positive [(Years, "1"), (Months, "2")];
    year_month_negative_months: xsd::YearMonthDuration::parse_lexical, "-P2M" => Negative [(Months, "2")];
    year_month_zero_months: xsd::YearMonthDuration::parse_lexical, "P0M" => Positive [(Months, "0")];
}

macro_rules! refused {
    ($($name:ident: $parse:path, $profile:ident, $text:expr => $position:expr, $expected:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let error = $parse($text).unwrap_err();
                let expected = error.expected().to_string();
                assert_eq!((error.profile(), error.position(), expected.as_str()), (Profile::$profile, $position, $expected));
            }
        )*
    };
}

refused! {
    duration_designator_alone: xsd::Duration::parse_lexical, XsdDuration, "P" => 1, "a digit or the time designator T";
    duration_time_designator_alone: xsd::Duration::parse_lexical, XsdDuration, "PT" => 2, "a digit";
    duration_time_designator_last: xsd::Duration::parse_lexical, XsdDuration, "P1DT" => 4, "a digit";
    duration_weeks: xsd::Duration::parse_lexical, XsdDuration, "P1W" => 2, "a digit or a designator (Y, M or D)";
    duration_fraction_of_days: xsd::Duration::parse_lexical, XsdDuration, "P1.5D" => 2, "a digit or a designator (Y, M or D)";
    duration_comma: xsd::Duration::parse_lexical, XsdDuration, "PT0,5S" => 3, "a digit, a full stop or a designator (H, M or S)";
    duration_plus_sign: xsd::Duration::parse_lexical, XsdDuration, "+P1D" => 0, "a minus sign or the duration designator P";
    duration_lowercase_designator: xsd::Duration::parse_lexical, XsdDuration, "p1D" => 0, "a minus sign or the duration designator P";
    duration_minus_before_a_number: xsd::Duration::parse_lexical, XsdDuration, "P-1D" => 1, "a digit or the time designator T";
    duration_fraction_of_hours: xsd::Duration::parse_lexical, XsdDuration, "PT1.5H" => 5, "a digit or the designator S";
    duration_hours_after_minutes: xsd::Duration::parse_lexical, XsdDuration, "P1DT1M1H" => 7, "a digit, a full stop or the designator S";
    duration_no_digit_before_the_full_stop: xsd::Duration::parse_lexical, XsdDuration, "PT.5S" => 2, "a digit";
    duration_no_digit_after_the_full_stop: xsd::Duration::parse_lexical, XsdDuration, "PT1.S" => 4, "a digit";
    duration_full_stop_alone: xsd::Duration::parse_lexical, XsdDuration, "PT.S" => 2, "a digit";
    duration_no_digit_before_the_full_stop_after_minutes: xsd::Duration::parse_lexical, XsdDuration, "PT2M.5S" => 4, "a digit or the end of the duration";
    duration_minus_alone: xsd::Duration::parse_lexical, XsdDuration, "-" => 1, "the duration designator P";
    duration_empty: xsd::Duration::parse_lexical, XsdDuration, "" => 0, "a minus sign or the duration designator P";
    day_time_years: xsd::DayTimeDuration::parse_lexical, XsdDayTimeDuration, "P1Y" => 2, "a digit or the designator D";
    day_time_months: xsd::DayTimeDuration::parse_lexical, XsdDayTimeDuration, "P1M" => 2, "a digit or the designator D";
    day_time_time_designator_last: xsd::DayTimeDuration::parse_lexical, XsdDayTimeDuration, "P1DT" => 4, "a digit";
    day_time_no_digit_before_the_full_stop: xsd::DayTimeDuration::parse_lexical, XsdDayTimeDuration, "P1DT.5S" => 4, "a digit";
    day_time_no_digit_after_the_full_stop: xsd::DayTimeDuration::parse_lexical, XsdDayTimeDuration, "P1DT5.S" => 6, "a digit";
    year_month_days: xsd::YearMonthDuration::parse_lexical, XsdYearMonthDuration, "P1D" => 2, "a digit or a designator (Y or M)";
    year_month_time_after_years: xsd::YearMonthDuration::parse_lexical, XsdYearMonthDuration, "P1YT1H" => 3, "a digit or the end of the duration";
    year_month_days_after_months: xsd::YearMonthDuration::parse_lexical, XsdYearMonthDuration, "P1Y2M3D" => 5, "the end of the duration";
    year_month_time_alone: xsd::YearMonthDuration::parse_lexical, XsdYearMonthDuration, "PT1S" => 1, "a digit";
}

#[test]
fn tmp_1_w3c_simple086_needs_a_digit_on_both_sides() {
    let position = |text: &str| xsd::Duration::parse_lexical(text).map(|_| ()).map_err(|error| error.position());
    assert_eq!(position("PT12H30M12.5S"), Ok(()));
    assert_eq!(position("PT12H30M12.S"), Err(11));
    assert_eq!(position("PT12H30M.5S"), Err(8));
}

#[test]
fn syntax_error_messages_name_the_datatype() {
    let messages = [
        xsd::Duration::parse_lexical("P1W").unwrap_err().to_string(),
        xsd::DayTimeDuration::parse_lexical("P1Y").unwrap_err().to_string(),
        xsd::YearMonthDuration::parse_lexical("P1Y2M3D").unwrap_err().to_string(),
    ];
    assert_eq!(
        messages,
        [
            "not an xsd:duration: expected a digit or a designator (Y, M or D) at position 2",
            "not an xsd:dayTimeDuration: expected a digit or the designator D at position 2",
            "not an xsd:yearMonthDuration: expected the end of the duration at position 5",
        ]
    );
}

#[test]
fn digits_convert_to_an_integer_up_to_u128() {
    let integer = |text: &str| {
        let lexical = xsd::Duration::parse_lexical(text).unwrap();
        lexical.element(Unit::Seconds).unwrap().number().integer().to_u128()
    };
    assert_eq!(integer("PT0.5S"), Some(0));
    assert_eq!(integer(&format!("PT{}S", u128::MAX)), Some(u128::MAX));
    assert_eq!(integer("PT340282366920938463463374607431768211456S"), None);
}

#[test]
fn profiles_are_named_padded_as_text_is() {
    assert_eq!(format!("[{:<14}]", Profile::XsdDuration), "[xsd:duration  ]");
}

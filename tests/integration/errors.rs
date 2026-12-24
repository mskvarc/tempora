use core::error::Error;
use pretty_assertions::assert_eq;
use tempora::{
    DecimalOutOfRange,
    ParseDecimalError,
    Unit,
    iso::{self, BuildError},
    lexical::SyntaxError,
    utc_without_leap_seconds::LengthError,
    xsd::{self, FromIsoError, NegativeDuration, NotDayTimeDuration, NotYearMonthDuration, OutOfRange},
};

const DECIMAL_OUT_OF_RANGE: &str = "number out of range: its digits exceed 2^128 - 1 or it has more than 38 fractional digits";
const MONTHS_OUT_OF_RANGE: &str = "months out of range: above 18446744073709551615";
const SECONDS_OUT_OF_RANGE: &str = "seconds out of range: their digits exceed 2^128 - 1 or they have more than 38 fractional digits";

fn iso_syntax() -> SyntaxError {
    iso::Duration::parse_lexical("P1Y1W").unwrap_err()
}

fn xsd_syntax() -> SyntaxError {
    xsd::Duration::parse_lexical("P1W").unwrap_err()
}

macro_rules! messages {
    ($($name:ident: $error:expr => $message:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let error: Box<dyn Error + Send + Sync> = Box::new($error);
                assert_eq!(error.to_string(), $message);
                assert_eq!(format!("{error:>200.3}"), $message, "a width or a precision changes the message");
                assert!(error.source().is_none(), "{error:?} has a source");
            }
        )*
    };
}

messages! {
    syntax: iso_syntax() => "not an ISO 8601 duration: expected a digit, a comma, a full stop or a designator (M or D) at position 4";
    decimal_out_of_range: DecimalOutOfRange => DECIMAL_OUT_OF_RANGE;
    parse_decimal_syntax: ParseDecimalError::Syntax { position: 7 } => "not a decimal: expected digits, then optionally a full stop and digits; reading stopped at position 7";
    parse_decimal_out_of_range: ParseDecimalError::OutOfRange(DecimalOutOfRange) => DECIMAL_OUT_OF_RANGE;
    iso_parse_syntax: iso::ParseError::Syntax(iso_syntax()) => "not an ISO 8601 duration: expected a digit, a comma, a full stop or a designator (M or D) at position 4";
    iso_parse_out_of_range: iso::ParseError::OutOfRange { unit: Unit::Hours } => "hours out of range: the number's digits exceed 2^128 - 1 or it has more than 38 fractional digits";
    build_weeks_combined: BuildError::WeeksCombined => "weeks with another component: ISO 8601 writes weeks alone";
    build_fraction_before_lowest: BuildError::FractionBeforeLowest { unit: Unit::Days } => "fraction on days: only the lowest non-zero component may have one";
    length_calendar_months: LengthError::CalendarMonths => "no fixed length: the duration has years or months, and a month lasts 28 to 31 days";
    length_finer_than_nanosecond: LengthError::FinerThanNanosecond => "finer than a nanosecond: the seconds have more than 9 fractional digits";
    length_out_of_range: LengthError::OutOfRange => "length out of range: above 18446744073709551615.999999999 seconds";
    length_negative: LengthError::Negative => "negative duration: a core::time::Duration is non-negative";
    xsd_months_out_of_range: OutOfRange::Months => MONTHS_OUT_OF_RANGE;
    xsd_seconds_out_of_range: OutOfRange::Seconds => SECONDS_OUT_OF_RANGE;
    xsd_parse_syntax: xsd::ParseError::Syntax(xsd_syntax()) => "not an xsd:duration: expected a digit or a designator (Y, M or D) at position 2";
    xsd_parse_months_out_of_range: xsd::ParseError::OutOfRange(OutOfRange::Months) => MONTHS_OUT_OF_RANGE;
    xsd_parse_seconds_out_of_range: xsd::ParseError::OutOfRange(OutOfRange::Seconds) => SECONDS_OUT_OF_RANGE;
    not_day_time_duration: NotDayTimeDuration => "not an xsd:dayTimeDuration: the duration has months";
    not_year_month_duration: NotYearMonthDuration => "not an xsd:yearMonthDuration: the duration has seconds";
    from_iso_not_whole_months: FromIsoError::NotWholeMonths => "not whole months: the years and months make a fraction of a month";
    from_iso_out_of_range: FromIsoError::OutOfRange(OutOfRange::Seconds) => SECONDS_OUT_OF_RANGE;
    from_iso_not_day_time_duration: FromIsoError::NotDayTimeDuration => "not an xsd:dayTimeDuration: the duration has years or months";
    from_iso_not_year_month_duration: FromIsoError::NotYearMonthDuration => "not an xsd:yearMonthDuration: the duration has weeks, days, hours, minutes or seconds";
    negative_duration: NegativeDuration => "negative duration: an ISO 8601 duration is non-negative";
}

#[test]
fn errors_convert_into_the_errors_that_hold_them() {
    assert_eq!(ParseDecimalError::from(DecimalOutOfRange), ParseDecimalError::OutOfRange(DecimalOutOfRange));
    assert_eq!(iso::ParseError::from(iso_syntax()), iso::ParseError::Syntax(iso_syntax()));
    assert_eq!(xsd::ParseError::from(xsd_syntax()), xsd::ParseError::Syntax(xsd_syntax()));
    assert_eq!(xsd::ParseError::from(OutOfRange::Months), xsd::ParseError::OutOfRange(OutOfRange::Months));
    assert_eq!(FromIsoError::from(OutOfRange::Seconds), FromIsoError::OutOfRange(OutOfRange::Seconds));
}

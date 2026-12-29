use crate::support::{decimal, hash};
use core::{cmp::Ordering, time};
use pretty_assertions::assert_eq;
use tempora::{
    Decimal,
    Sign,
    iso,
    utc_without_leap_seconds::LengthError,
    xsd::{DayTimeDuration, Duration, FromIsoError, NegativeDuration, NotDayTimeDuration, NotYearMonthDuration, OutOfRange, ParseError, YearMonthDuration},
};

fn duration(text: &str) -> Duration {
    text.parse().unwrap_or_else(|error| panic!("{text} does not read: {error}"))
}

macro_rules! canonical {
    ($($name:ident: $type:ty, $text:expr => $written:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let value: $type = $text.parse().unwrap_or_else(|error| panic!("{}: {error}", $text));
                assert_eq!(value.to_string(), $written);
            }
        )*
    };
}

canonical! {
    months_below_a_year: Duration, "P9Y11M" => "P9Y11M";
    twelve_months_carry_into_a_year: Duration, "P9Y12M" => "P10Y";
    every_carry_with_a_sign: Duration, "-P9Y12M1DT24H01M1.0001S" => "-P10Y2DT1M1.0001S";
    zero_days_are_zero: Duration, "P0D" => "PT0S";
    negative_zero_is_zero: Duration, "-P0Y" => "PT0S";
    zero_seconds_beside_months_dropped: Duration, "P1MT0S" => "P1M";
    a_day_of_hours_carries: Duration, "P0Y1M0DT24H" => "P1M1D";
    one_nanosecond_negative: Duration, "-PT0.000000001S" => "-PT0.000000001S";
    minutes_past_an_hour_carry: Duration, "PT1H92M" => "PT2H32M";
    seconds_past_a_minute_carry: Duration, "PT1M75S" => "PT2M15S";
    trailing_fraction_zeros_dropped: Duration, "PT1.0000000000000S" => "PT1S";
    ten_fraction_digits: Duration, "PT1.1234567891S" => "PT1.1234567891S";
    largest_months: Duration, "P18446744073709551615M" => "P1537228672809129301Y3M";
    day_time_carries: DayTimeDuration, "-P1DT24H01M1.0001S" => "-P2DT1M1.0001S";
    day_time_largest_signed_long: DayTimeDuration, "PT9223372036854775807S" => "P106751991167300DT15H30M7S";
    day_time_negative_zero: DayTimeDuration, "-PT0S" => "PT0S";
    day_time_hours_below_a_day: DayTimeDuration, "PT23H59M59.9S" => "PT23H59M59.9S";
    year_month_zero: YearMonthDuration, "P0M" => "P0M";
    year_month_negative_zero: YearMonthDuration, "-P0Y" => "P0M";
    year_month_largest_months: YearMonthDuration, "-P1537228672809129301Y3M" => "-P1537228672809129301Y3M";
    year_month_carry: YearMonthDuration, "-P1Y12M" => "-P2Y";
}

#[test]
fn a_value_has_one_sign_its_months_and_its_seconds() {
    let value = duration("-P1Y2DT1.5S");
    assert_eq!((value.sign(), value.months(), value.seconds()), (Sign::Negative, 12, decimal(1_728_015, 1)));
    assert!(!value.is_zero());
}

#[test]
fn zero_is_positive_whatever_the_sign() {
    assert_eq!(Duration::new(Sign::Negative, 0, Decimal::ZERO), Duration::ZERO);
    assert_eq!(DayTimeDuration::new(Sign::Negative, Decimal::ZERO), DayTimeDuration::ZERO);
    assert_eq!(YearMonthDuration::new(Sign::Negative, 0), YearMonthDuration::ZERO);
    assert_eq!(Duration::ZERO.sign(), Sign::Positive);
    assert!(Duration::ZERO.is_zero());
}

#[test]
fn defaults_are_zero() {
    assert_eq!(Duration::default(), Duration::ZERO);
    assert_eq!(DayTimeDuration::default(), DayTimeDuration::ZERO);
    assert_eq!(YearMonthDuration::default(), YearMonthDuration::ZERO);
    assert_eq!(Sign::default(), Sign::Positive);
}

#[test]
fn equality_is_identity_of_months_and_seconds() {
    assert_eq!(duration("P1Y"), duration("P12M"));
    assert_eq!(duration("P1D"), duration("PT24H"));
    assert_eq!(duration("PT1M"), duration("PT60S"));
    assert_eq!(duration("-P0D"), duration("PT0S"));
    assert_ne!(duration("P1M"), duration("P30D"));
    assert_ne!(duration("P1D"), duration("-P1D"));
}

#[test]
fn equal_values_hash_alike() {
    assert_eq!(hash(&duration("P1Y")), hash(&duration("P12M")));
    assert_eq!(
        hash(&"PT24H".parse::<DayTimeDuration>().unwrap()),
        hash(&"P1D".parse::<DayTimeDuration>().unwrap())
    );
    assert_eq!(
        hash(&"P12M".parse::<YearMonthDuration>().unwrap()),
        hash(&"P1Y".parse::<YearMonthDuration>().unwrap())
    );
}

#[test]
fn months_go_up_to_u64_max() {
    let largest_years = "P1537228672809129301Y";
    assert_eq!(largest_years.parse::<Duration>().map(|value| value.months()), Ok(18_446_744_073_709_551_612));
    assert_eq!(
        largest_years.parse::<YearMonthDuration>().map(|value| value.months()),
        Ok(18_446_744_073_709_551_612)
    );
    assert_eq!("P18446744073709551615M".parse::<Duration>().map(|value| value.months()), Ok(u64::MAX));
    for text in ["P1537228672809129302Y", "P1537228672809129301Y4M", "P18446744073709551616M"] {
        assert_eq!(text.parse::<Duration>(), Err(ParseError::OutOfRange(OutOfRange::Months)), "{text}");
        assert_eq!(text.parse::<YearMonthDuration>(), Err(ParseError::OutOfRange(OutOfRange::Months)), "{text}");
    }
    assert_eq!(format!("P{}0Y", u128::MAX).parse::<Duration>(), Err(ParseError::OutOfRange(OutOfRange::Months)));
}

#[test]
fn a_duration_takes_48_bytes() {
    assert_eq!(size_of::<Duration>(), 48);
}

#[test]
fn seconds_past_a_decimal_are_out_of_range() {
    let days = format!("P{}D", u128::MAX / 86_400 + 1);
    assert_eq!(days.parse::<Duration>(), Err(ParseError::OutOfRange(OutOfRange::Seconds)));
    let fine = format!("PT0.{}1S", "0".repeat(38));
    assert_eq!(fine.parse::<DayTimeDuration>(), Err(ParseError::OutOfRange(OutOfRange::Seconds)));
    assert_eq!(format!("P{}D", u128::MAX / 86_400).parse::<Duration>().map(|value| value.months()), Ok(0));
    for text in [
        format!("PT{}0H", u128::MAX),
        format!("PT{}0S", u128::MAX),
        format!("P{}DT0.5S", u128::MAX / 86_400),
    ] {
        assert_eq!(text.parse::<Duration>(), Err(ParseError::OutOfRange(OutOfRange::Seconds)), "{text}");
    }
}

#[test]
fn syntax_errors_pass_through() {
    let error = "P1W".parse::<Duration>().unwrap_err();
    let ParseError::Syntax(syntax) = error else {
        panic!("{error:?} is not a syntax error")
    };
    assert_eq!(syntax.position(), 2);
    assert_eq!(error.to_string(), syntax.to_string());
}

#[test]
fn errors_say_why_there_is_no_value() {
    assert_eq!(OutOfRange::Months.to_string(), "months out of range: above 18446744073709551615");
    assert_eq!(
        OutOfRange::Seconds.to_string(),
        "seconds out of range: their digits exceed 2^128 - 1 or they have more than 38 fractional digits"
    );
    assert_eq!(ParseError::OutOfRange(OutOfRange::Months).to_string(), OutOfRange::Months.to_string());
    assert_eq!(NotDayTimeDuration.to_string(), "not an xsd:dayTimeDuration: the duration has months");
    assert_eq!(NotYearMonthDuration.to_string(), "not an xsd:yearMonthDuration: the duration has seconds");
    assert_eq!(NegativeDuration.to_string(), "negative duration: an ISO 8601 duration is non-negative");
}

macro_rules! order {
    ($($name:ident: $left:expr => [$($right:expr),+] $ordering:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let left = duration($left);
                for right in [$($right),+] {
                    let right = duration(right);
                    let ordering: Option<Ordering> = $ordering;
                    assert_eq!(left.partial_cmp(&right), ordering, "{} against {right}", $left);
                    assert_eq!(right.partial_cmp(&left), ordering.map(Ordering::reverse), "{right} against {}", $left);
                }
            }
        )*
    };
}

order! {
    year_above_364_days: "P1Y" => ["P364D"] Some(Ordering::Greater);
    year_against_365_and_366_days: "P1Y" => ["P365D", "P366D"] None;
    year_below_367_days: "P1Y" => ["P367D"] Some(Ordering::Less);
    month_above_27_days: "P1M" => ["P27D"] Some(Ordering::Greater);
    month_against_28_to_31_days: "P1M" => ["P28D", "P29D", "P30D", "P31D"] None;
    month_below_32_days: "P1M" => ["P32D"] Some(Ordering::Less);
    five_months_above_149_days: "P5M" => ["P149D"] Some(Ordering::Greater);
    five_months_against_150_to_153_days: "P5M" => ["P150D", "P151D", "P152D", "P153D"] None;
    five_months_below_154_days: "P5M" => ["P154D"] Some(Ordering::Less);
    nine_months_below_276_days: "P9M" => ["P276D"] Some(Ordering::Less);
    negative_year_below_negative_364_days: "-P1Y" => ["-P364D"] Some(Ordering::Less);
    negative_month_against_negative_30_days: "-P1M" => ["-P30D"] None;
    negative_two_months_below_a_negative_month_and_30_days: "-P2M" => ["-P1M30D"] Some(Ordering::Less);
    ten_years_above_3650_days: "P10Y" => ["P3650D"] Some(Ordering::Greater);
    ten_years_against_3651_to_3653_days: "P10Y" => ["P3651D", "P3652D", "P3653D"] None;
    ten_years_below_3654_days: "P10Y" => ["P3654D"] Some(Ordering::Less);
    a_century_above_36523_days: "P100Y" => ["P36523D"] Some(Ordering::Greater);
    a_century_against_36524_and_36525_days: "P100Y" => ["P36524D", "P36525D"] None;
    a_century_below_36526_days: "P100Y" => ["P36526D"] Some(Ordering::Less);
    a_day_more_is_greater: "P1M1D" => ["P1M"] Some(Ordering::Greater);
    year_against_eleven_months_and_31_days: "P1Y" => ["P11M31D"] None;
    negative_below_zero_and_positive: "-P1D" => ["PT0S", "PT1S", "P1M"] Some(Ordering::Less);
    identical_values_are_equal: "P1Y" => ["P12M", "P0Y12M0D"] Some(Ordering::Equal);
    four_hundred_years_above_a_day_less: "P400Y" => ["P146096D"] Some(Ordering::Greater);
    four_hundred_years_below_a_day_more: "P400Y" => ["P146098D"] Some(Ordering::Less);
    largest_years_below_two_to_the_127_seconds: "P1537228672809129301Y" => ["PT170141183460469231731687303715884105728S"] Some(Ordering::Less);
    largest_years_above_a_signed_long_of_seconds: "P768614336404564650Y" => ["PT9223372036854775807S"] Some(Ordering::Greater);
    whole_cycles_against_their_days: "P1537228672809129200Y" => ["P561461243528488371831D"] None;
    whole_cycles_above_a_second_less: "P1537228672809129200Y" => ["P561461243528488371830DT23H59M59S"] Some(Ordering::Greater);
    whole_cycles_below_a_second_more: "P1537228672809129200Y" => ["P561461243528488371831DT1S"] Some(Ordering::Less);
    negative_whole_cycles_above_a_second_more: "-P1537228672809129200Y" => ["-P561461243528488371831DT1S"] Some(Ordering::Greater);
    a_month_past_the_largest_seconds: "P1MT340282366920938463463374607431768211454S" => ["PT340282366920938463463374607431768211455S"] Some(Ordering::Greater);
    fractions_of_a_second_compare: "PT0.5S" => ["PT0.25S", "-PT1S"] Some(Ordering::Greater);
}

#[test]
fn durations_that_only_reach_the_same_instants_are_not_equal() {
    let (years, days) = (duration("P400Y"), duration("P146097D"));
    assert_ne!(years, days);
    assert_eq!(years.partial_cmp(&days), None);
    assert_eq!(days.partial_cmp(&years), None);
}

#[test]
fn derived_datatypes_compare_totally() {
    let day_time = ["-P1D", "-PT1S", "-PT0.5S", "PT0S", "PT0.5S", "PT1S", "PT23H", "P1D"];
    let parsed: Vec<DayTimeDuration> = day_time.iter().map(|text| text.parse().unwrap()).collect();
    assert!(parsed.windows(2).all(|pair| pair[0] < pair[1]), "{day_time:?}");
    let year_month = ["-P2Y", "-P1M", "P0M", "P1M", "P11M", "P1Y"];
    let parsed: Vec<YearMonthDuration> = year_month.iter().map(|text| text.parse().unwrap()).collect();
    assert!(parsed.windows(2).all(|pair| pair[0] < pair[1]), "{year_month:?}");
}

#[test]
fn derived_datatypes_widen_to_duration() {
    let day_time: DayTimeDuration = "-PT36H".parse().unwrap();
    assert_eq!(Duration::from(day_time), duration("-P1DT12H"));
    let year_month: YearMonthDuration = "P14M".parse().unwrap();
    assert_eq!(Duration::from(year_month), duration("P1Y2M"));
}

#[test]
fn duration_narrows_to_a_derived_datatype_without_the_other_property() {
    assert_eq!(
        DayTimeDuration::try_from(duration("-P1D")).map(|value| value.to_string()).as_deref(),
        Ok("-P1D")
    );
    assert_eq!(DayTimeDuration::try_from(duration("P1MT1S")), Err(NotDayTimeDuration));
    assert_eq!(
        YearMonthDuration::try_from(duration("P13M")).map(|value| value.to_string()).as_deref(),
        Ok("P1Y1M")
    );
    assert_eq!(YearMonthDuration::try_from(duration("P1YT1S")), Err(NotYearMonthDuration));
    assert_eq!(YearMonthDuration::try_from(Duration::ZERO), Ok(YearMonthDuration::ZERO));
}

fn from_iso(text: &str) -> Result<Duration, FromIsoError> {
    Duration::try_from(text.parse::<iso::Duration>().unwrap())
}

#[test]
fn iso_components_become_months_and_seconds() {
    let value = from_iso("P1Y2M3DT4H5M6S").unwrap();
    assert_eq!((value.months(), value.seconds()), (14, Decimal::from_integer(273_906)));
    assert_eq!(from_iso("P2W").map(|value| value.seconds()), Ok(Decimal::from_integer(1_209_600)));
    assert_eq!(from_iso("P1.5D").map(|value| value.seconds()), Ok(Decimal::from_integer(129_600)));
    assert_eq!(from_iso("P0.5Y").map(|value| value.months()), Ok(6));
    assert_eq!(from_iso("PT0S"), Ok(Duration::ZERO));
}

#[test]
fn iso_fractions_of_a_month_have_no_xsd_value() {
    assert_eq!(from_iso("P0.5M"), Err(FromIsoError::NotWholeMonths));
    assert_eq!(from_iso("P0.1Y"), Err(FromIsoError::NotWholeMonths));
}

#[test]
fn iso_values_past_the_xsd_bounds_are_out_of_range() {
    assert_eq!(from_iso("P1537228672809129301Y3M").map(|value| value.months()), Ok(u64::MAX));
    assert_eq!(from_iso("P1537228672809129302Y"), Err(FromIsoError::OutOfRange(OutOfRange::Months)));
    let weeks = format!("P{}W", u128::MAX / 604_800 + 1);
    assert_eq!(from_iso(&weeks), Err(FromIsoError::OutOfRange(OutOfRange::Seconds)));
}

#[test]
fn iso_durations_without_months_become_day_time_durations() {
    let day_time = |text: &str| DayTimeDuration::try_from(text.parse::<iso::Duration>().unwrap());
    assert_eq!(day_time("P1DT0.5S").map(|value| value.to_string()).as_deref(), Ok("P1DT0.5S"));
    assert_eq!(day_time("P2W").map(|value| value.seconds()), Ok(Decimal::from_integer(1_209_600)));
    assert_eq!(day_time("PT0S"), Ok(DayTimeDuration::ZERO));
    assert_eq!(day_time("P1M"), Err(FromIsoError::NotDayTimeDuration));
    assert_eq!(day_time("P0.5Y"), Err(FromIsoError::NotDayTimeDuration));
    let weeks = format!("P{}W", u128::MAX / 604_800 + 1);
    assert_eq!(day_time(&weeks), Err(FromIsoError::OutOfRange(OutOfRange::Seconds)));
}

#[test]
fn iso_durations_with_years_and_months_only_become_year_month_durations() {
    let year_month = |text: &str| YearMonthDuration::try_from(text.parse::<iso::Duration>().unwrap());
    assert_eq!(year_month("P1Y14M").map(|value| value.to_string()).as_deref(), Ok("P2Y2M"));
    assert_eq!(year_month("P0.5Y").map(|value| value.months()), Ok(6));
    assert_eq!(year_month("PT0S"), Ok(YearMonthDuration::ZERO));
    assert_eq!(year_month("P1D"), Err(FromIsoError::NotYearMonthDuration));
    assert_eq!(year_month("P1537228672809129302YT1S"), Err(FromIsoError::NotYearMonthDuration));
    assert_eq!(year_month("P0.5M"), Err(FromIsoError::NotWholeMonths));
    assert_eq!(year_month("P1537228672809129302Y"), Err(FromIsoError::OutOfRange(OutOfRange::Months)));
}

#[test]
fn iso_conversion_errors_say_why() {
    assert_eq!(
        from_iso("P0.5M").unwrap_err().to_string(),
        "not whole months: the years and months make a fraction of a month"
    );
    let day_time = DayTimeDuration::try_from("P1Y".parse::<iso::Duration>().unwrap()).unwrap_err();
    assert_eq!(day_time.to_string(), "not an xsd:dayTimeDuration: the duration has years or months");
    let year_month = YearMonthDuration::try_from("P1W".parse::<iso::Duration>().unwrap()).unwrap_err();
    assert_eq!(
        year_month.to_string(),
        "not an xsd:yearMonthDuration: the duration has weeks, days, hours, minutes or seconds"
    );
}

#[test]
fn xsd_values_become_their_canonical_components() {
    let written = |text: &str| iso::Duration::try_from(duration(text)).map(|value| value.to_string());
    assert_eq!(written("P1Y2M3DT4H5M6S").as_deref(), Ok("P1Y2M3DT4H5M6S"));
    assert_eq!(written("P14M").as_deref(), Ok("P1Y2M"));
    assert_eq!(written("PT36H").as_deref(), Ok("P1DT12H"));
    assert_eq!(written("PT90.5S").as_deref(), Ok("PT1M30.5S"));
    assert_eq!(written("-P0D").as_deref(), Ok("PT0S"));
    assert_eq!(written("-P1D"), Err(NegativeDuration));
}

#[test]
fn canonical_forms_pad_as_text_does() {
    assert_eq!(format!("[{:>8}]", duration("-P1D")), "[    -P1D]");
    assert_eq!(format!("[{:<8}]", "PT36H".parse::<DayTimeDuration>().unwrap()), "[P1DT12H ]");
    assert_eq!(format!("[{:^7}]", "P14M".parse::<YearMonthDuration>().unwrap()), "[ P1Y2M ]");
}

#[test]
fn a_precision_does_not_cut_a_canonical_form() {
    assert_eq!(format!("{:.5}", duration("-P1DT2H")), "-P1DT2H");
    assert_eq!(format!("{:.4}", "PT90M".parse::<DayTimeDuration>().unwrap()), "PT1H30M");
    assert_eq!(format!("[{:>7.3}]", "P14M".parse::<YearMonthDuration>().unwrap()), "[  P1Y2M]");
}

#[test]
fn core_durations_convert_to_and_from_day_time_durations() {
    let day_time = |text: &str| text.parse::<DayTimeDuration>().unwrap();
    assert_eq!(DayTimeDuration::from(time::Duration::from_millis(129_600_500)).to_string(), "P1DT12H0.5S");
    assert_eq!(DayTimeDuration::from(time::Duration::ZERO), DayTimeDuration::ZERO);
    assert_eq!(time::Duration::try_from(day_time("P1DT12H0.5S")), Ok(time::Duration::from_millis(129_600_500)));
    assert_eq!(time::Duration::try_from(day_time("-PT0S")), Ok(time::Duration::ZERO));
    assert_eq!(time::Duration::try_from(day_time("-PT1S")), Err(LengthError::Negative));
    assert_eq!(time::Duration::try_from(day_time("PT0.0000000001S")), Err(LengthError::FinerThanNanosecond));
    assert_eq!(time::Duration::try_from(day_time("PT18446744073709551616S")), Err(LengthError::OutOfRange));
    let max = time::Duration::MAX;
    assert_eq!(time::Duration::try_from(DayTimeDuration::from(max)), Ok(max));
}

#[test]
fn core_durations_convert_to_and_from_durations() {
    assert_eq!(Duration::from(time::Duration::from_millis(129_600_500)).to_string(), "P1DT12H0.5S");
    assert_eq!(Duration::from(time::Duration::ZERO), Duration::ZERO);
    assert_eq!(time::Duration::try_from(duration("P1DT12H0.5S")), Ok(time::Duration::from_millis(129_600_500)));
    assert_eq!(time::Duration::try_from(duration("-PT0S")), Ok(time::Duration::ZERO));
    assert_eq!(time::Duration::try_from(duration("P1M")), Err(LengthError::CalendarMonths));
    assert_eq!(time::Duration::try_from(duration("-P1MT1S")), Err(LengthError::CalendarMonths));
    assert_eq!(time::Duration::try_from(duration("-PT1S")), Err(LengthError::Negative));
    assert_eq!(time::Duration::try_from(duration("PT0.0000000001S")), Err(LengthError::FinerThanNanosecond));
    assert_eq!(time::Duration::try_from(duration("PT18446744073709551616S")), Err(LengthError::OutOfRange));
    let max = time::Duration::MAX;
    assert_eq!(time::Duration::try_from(Duration::from(max)), Ok(max));
}

#[test]
fn derived_values_become_their_canonical_components() {
    let day_time = |text: &str| iso::Duration::try_from(text.parse::<DayTimeDuration>().unwrap()).map(|value| value.to_string());
    let year_month = |text: &str| iso::Duration::try_from(text.parse::<YearMonthDuration>().unwrap()).map(|value| value.to_string());
    assert_eq!(day_time("PT36H").as_deref(), Ok("P1DT12H"));
    assert_eq!(day_time("-PT0S").as_deref(), Ok("PT0S"));
    assert_eq!(day_time("-PT1S"), Err(NegativeDuration));
    assert_eq!(year_month("P14M").as_deref(), Ok("P1Y2M"));
    assert_eq!(year_month("-P1M"), Err(NegativeDuration));
}

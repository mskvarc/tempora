use crate::support::{decimal, hash};
use core::time;
use pretty_assertions::assert_eq;
use tempora::{
    Decimal,
    DecimalOutOfRange,
    TimeScale,
    Unit,
    iso::{BuildError, Builder, Duration, ParseError},
};

fn duration(text: &str) -> Duration {
    text.parse().unwrap_or_else(|error| panic!("{text} does not read: {error}"))
}

macro_rules! canonical {
    ($($name:ident: $text:expr => $written:expr;)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(duration($text).to_string(), $written);
            }
        )*
    };
}

canonical! {
    every_unit_but_weeks: "P3Y6M4DT12H30M5S" => "P3Y6M4DT12H30M5S";
    comma_becomes_a_full_stop: "PT0,5S" => "PT0.5S";
    leading_zero_dropped: "P01D" => "P1D";
    trailing_fraction_zero_dropped: "PT7.50S" => "PT7.5S";
    zero_fraction_dropped: "PT5.0S" => "PT5S";
    zero_component_dropped: "P1DT0S" => "P1D";
    weeks_kept: "P2W" => "P2W";
    fraction_of_weeks_kept: "P1.5W" => "P1.5W";
    minutes_not_carried_into_hours: "PT90M" => "PT90M";
    days_past_f32_precision: "P16777217D" => "P16777217D";
    seventeen_fraction_digits: "PT1.23456789123456789S" => "PT1.23456789123456789S";
    zero_days: "P0D" => "PT0S";
    zero_seconds: "PT0S" => "PT0S";
    every_clock_unit_zero: "PT0H0M0S" => "PT0S";
    zero_weeks: "P0W" => "PT0S";
    calendar_part_only: "P1Y2M" => "P1Y2M";
    clock_part_only: "PT4H5M" => "PT4H5M";
    fifteen_characters: "P1Y2M3DT4H5M60S" => "P1Y2M3DT4H5M60S";
    sixteen_characters: "P1Y2M3DT4H5M600S" => "P1Y2M3DT4H5M600S";
    seventeen_characters: "P1Y2M3DT4H5M6000S" => "P1Y2M3DT4H5M6000S";
    thirty_three_characters: "P1111Y22222M33333DT44444H55555M6S" => "P1111Y22222M33333DT44444H55555M6S";
}

#[test]
fn zero_forms_are_zero() {
    for text in ["P0D", "PT0S", "PT0H0M0S", "P0W"] {
        assert!(duration(text).is_zero(), "{text}");
        assert_eq!(duration(text), Duration::ZERO, "{text}");
    }
    assert!(!duration("PT0.1S").is_zero());
}

#[test]
fn default_is_zero() {
    assert_eq!(Duration::default(), Duration::ZERO);
}

macro_rules! equality {
    ($($name:ident: $left:expr, $right:expr => $equal:expr;)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(duration($left) == duration($right), $equal);
            }
        )*
    };
}

equality! {
    trailing_fraction_zero: "PT7.50S", "PT7.5S" => true;
    zero_days_and_zero_seconds: "P0D", "PT0S" => true;
    day_and_twenty_four_hours: "P1D", "PT24H" => false;
    sixty_minutes_and_an_hour: "PT60M", "PT1H" => false;
    twelve_months_and_a_year: "P12M", "P1Y" => false;
    two_weeks_and_fourteen_days: "P2W", "P14D" => false;
}

#[test]
fn days_past_the_mantissa_are_out_of_range() {
    let error = "P340282366920938463463374607431768211456D".parse::<Duration>();
    assert_eq!(error, Err(ParseError::OutOfRange { unit: Unit::Days }));
}

#[test]
fn seconds_finer_than_thirty_eight_digits_are_out_of_range() {
    let error = format!("PT0.{}1S", "0".repeat(38)).parse::<Duration>();
    assert_eq!(error, Err(ParseError::OutOfRange { unit: Unit::Seconds }));
}

#[test]
fn equal_values_hash_alike() {
    assert_eq!(hash(&duration("PT7.50S")), hash(&duration("PT7.5S")));
    assert_eq!(hash(&duration("P0D")), hash(&Duration::ZERO));
}

#[test]
fn units_are_named_designated_and_scaled_in_written_order() {
    let names: Vec<String> = Unit::ALL.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["years", "months", "weeks", "days", "hours", "minutes", "seconds"]);
    assert_eq!(Unit::ALL.map(Unit::designator), ['Y', 'M', 'W', 'D', 'H', 'M', 'S']);
    let (calendar, clock) = (TimeScale::Calendar, TimeScale::Clock);
    assert_eq!(Unit::ALL.map(Unit::time_scale), [calendar, calendar, calendar, calendar, clock, clock, clock]);
    assert_eq!(format!("[{:>7}]", Unit::Days), "[   days]");
}

#[test]
fn the_first_number_out_of_range_is_named_after_the_syntax_is_checked() {
    let past = "340282366920938463463374607431768211456";
    assert_eq!(
        format!("P{past}Y{past}D").parse::<Duration>(),
        Err(ParseError::OutOfRange { unit: Unit::Years })
    );
    assert!(matches!(format!("P{past}Y1W").parse::<Duration>(), Err(ParseError::Syntax(_))));
}

#[test]
fn the_longest_canonical_form_reads_back() {
    let most = Decimal::from_integer(u128::MAX);
    let longest = Duration::builder()
        .years(most)
        .months(most)
        .days(most)
        .hours(most)
        .minutes(most)
        .seconds(decimal(u128::MAX, 1))
        .build()
        .unwrap();
    let text = longest.to_string();
    assert_eq!(text.len(), 243);
    assert_eq!(duration(&text), longest);
}

#[test]
fn errors_name_the_unit() {
    let error = "PT340282366920938463463374607431768211456M".parse::<Duration>().unwrap_err();
    assert_eq!(error, ParseError::OutOfRange { unit: Unit::Minutes });
    assert_eq!(
        error.to_string(),
        "minutes out of range: the number's digits exceed 2^128 - 1 or it has more than 38 fractional digits"
    );
    let error = Duration::builder().months(decimal(15, 1)).hours(Decimal::from_integer(1)).build().unwrap_err();
    assert_eq!(error.to_string(), "fraction on months: only the lowest non-zero component may have one");
    let error = Duration::builder()
        .weeks(Decimal::from_integer(1))
        .days(Decimal::from_integer(1))
        .build()
        .unwrap_err();
    assert_eq!(error.to_string(), "weeks with another component: ISO 8601 writes weeks alone");
}

#[test]
fn syntax_errors_pass_through() {
    let error = "P1W2D".parse::<Duration>().unwrap_err();
    let ParseError::Syntax(syntax) = error else {
        panic!("{error:?} is not a syntax error")
    };
    assert_eq!(syntax.position(), 3);
    assert_eq!(error.to_string(), syntax.to_string());
}

#[test]
fn debug_writes_the_canonical_form() {
    assert_eq!(format!("{:?}", duration("P1Y0DT0,50S")), "Duration(P1YT0.5S)");
    assert_eq!(format!("{:?}", Duration::ZERO), "Duration(PT0S)");
}

#[test]
fn builder_debug_writes_the_components_set() {
    let builder = Duration::builder().weeks(Decimal::from_integer(1)).days(decimal(15, 1));
    assert_eq!(format!("{builder:?}"), "Builder(P1W1.5D)");
}

#[test]
fn builder_debug_writes_a_component_of_every_unit_at_its_longest() {
    let finest = decimal(1, 38);
    let builder = Unit::ALL.into_iter().fold(Duration::builder(), |builder, unit| builder.set(unit, finest));
    let number = format!("0.{}1", "0".repeat(37));
    assert_eq!(
        format!("{builder:?}"),
        format!("Builder(P{number}Y{number}M{number}W{number}DT{number}H{number}M{number}S)")
    );
}

#[test]
fn builder_sets_a_component_by_its_unit() {
    let built = Duration::builder().set(Unit::Minutes, Decimal::from_integer(90)).build();
    assert_eq!(built, Ok(duration("PT90M")));
}

#[test]
fn builder_starts_from_a_duration() {
    let built = Builder::from(duration("P1DT2H")).set(Unit::Hours, Decimal::ZERO).seconds(decimal(5, 1)).build();
    assert_eq!(built, Ok(duration("P1DT0.5S")));
    assert_eq!(Builder::from(duration("P2W")).build(), Ok(duration("P2W")));
}

#[test]
fn builder_refuses_a_fraction_above_the_lowest_component() {
    let built = Duration::builder().days(decimal(15, 1)).hours(Decimal::from_integer(2)).build();
    assert_eq!(built, Err(BuildError::FractionBeforeLowest { unit: Unit::Days }));
}

#[test]
fn builder_accepts_a_fraction_on_the_lowest_component() {
    let built = Duration::builder().days(Decimal::from_integer(1)).hours(decimal(25, 1)).build();
    assert_eq!(built, Ok(duration("P1DT2.5H")));
    assert_eq!(Duration::builder().days(decimal(15, 1)).hours(Decimal::ZERO).build(), Ok(duration("P1.5D")));
}

#[test]
fn builder_refuses_weeks_with_days() {
    let built = Duration::builder().weeks(Decimal::from_integer(1)).days(Decimal::from_integer(1)).build();
    assert_eq!(built, Err(BuildError::WeeksCombined));
    let built = Duration::builder().weeks(decimal(15, 1)).days(Decimal::from_integer(1)).build();
    assert_eq!(built, Err(BuildError::WeeksCombined));
}

#[test]
fn builder_accepts_weeks_alone() {
    let built = Duration::builder().weeks(decimal(15, 1)).build();
    assert_eq!(built, Ok(duration("P1.5W")));
}

#[test]
fn builder_treats_zero_weeks_as_absent() {
    let built = Duration::builder().weeks(Decimal::ZERO).days(Decimal::from_integer(1)).build();
    assert_eq!(built, Ok(duration("P1D")));
}

#[test]
fn builder_builds_in_a_constant() {
    const NINETY_MINUTES: Result<Duration, BuildError> = Duration::builder().hours(Decimal::from_integer(1)).minutes(Decimal::from_integer(30)).build();
    const WEEKS_AND_DAYS: Result<Duration, BuildError> = Duration::builder().weeks(Decimal::from_integer(1)).days(Decimal::from_integer(1)).build();
    assert_eq!(NINETY_MINUTES, Ok(duration("PT1H30M")));
    assert_eq!(WEEKS_AND_DAYS, Err(BuildError::WeeksCombined));
}

#[test]
fn builder_without_components_is_zero() {
    assert_eq!(Duration::builder().build(), Ok(Duration::ZERO));
    assert_eq!(Builder::default(), Duration::builder());
}

#[test]
fn of_sets_one_component_and_leaves_the_others_zero() {
    let hours = Duration::of(Unit::Hours, Decimal::from_integer(2));
    assert_eq!(hours.to_string(), "PT2H");
    assert_eq!(hours.get(Unit::Hours), Decimal::from_integer(2));
    assert_eq!(hours.get(Unit::Days), Decimal::ZERO);
}

macro_rules! regrouping {
    ($($name:ident: $text:expr, $method:ident => $written:expr;)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(duration($text).$method().map(|duration| duration.to_string()), Ok($written.to_owned()));
            }
        )*
    };
}

regrouping! {
    years_and_months_as_months: "P1Y2M", with_years_as_months => "P14M";
    half_a_year_as_months: "P0.5Y", with_years_as_months => "P6M";
    tenth_of_a_year_as_months: "P0.1Y", with_years_as_months => "P1.2M";
    days_and_time_kept_beside_years_as_months: "P1Y3DT1H", with_years_as_months => "P12M3DT1H";
    months_without_years_kept: "P2M", with_years_as_months => "P2M";
    weeks_as_days: "P2W", with_weeks_as_days => "P14D";
    fraction_of_weeks_as_days: "P1.5W", with_weeks_as_days => "P10.5D";
    days_without_weeks_kept: "P3DT1H", with_weeks_as_days => "P3DT1H";
}

#[test]
fn regrouping_past_the_bound_is_out_of_range() {
    let years = Duration::of(Unit::Years, Decimal::from_integer(u128::MAX));
    assert_eq!(years.with_years_as_months(), Err(DecimalOutOfRange));
    let weeks = Duration::of(Unit::Weeks, Decimal::from_integer(u128::MAX));
    assert_eq!(weeks.with_weeks_as_days(), Err(DecimalOutOfRange));
}

#[test]
fn has_tells_whether_a_time_scale_has_a_non_zero_component() {
    assert!(duration("P1D").has(TimeScale::Calendar));
    assert!(duration("P1W").has(TimeScale::Calendar));
    assert!(!duration("P1D").has(TimeScale::Clock));
    assert!(duration("PT1H").has(TimeScale::Clock));
    assert!(!duration("PT1H").has(TimeScale::Calendar));
    assert!(!Duration::ZERO.has(TimeScale::Calendar));
}

#[test]
fn zero_and_time_scales_are_tested_in_a_constant() {
    const ZERO_IS_ZERO: bool = Duration::ZERO.is_zero();
    const HOURS_ARE_ON_THE_CLOCK: bool = Duration::of(Unit::Hours, Decimal::from_integer(1)).has(TimeScale::Clock);
    assert_eq!((ZERO_IS_ZERO, HOURS_ARE_ON_THE_CLOCK), (true, true));
}

#[test]
fn canonical_form_pads_as_text_does() {
    let duration = duration("PT1H30M");
    assert_eq!(format!("[{duration:>9}]"), "[  PT1H30M]");
    assert_eq!(format!("[{duration:-<9}]"), "[PT1H30M--]");
    assert_eq!(format!("[{duration:^9}]"), "[ PT1H30M ]");
    assert_eq!(format!("[{duration:9}]"), "[PT1H30M  ]");
    assert_eq!(format!("[{duration:é^10}]"), "[éPT1H30Méé]");
    assert_eq!(format!("[{duration:+010}]"), "[PT1H30M   ]");
    assert_eq!(format!("[{duration:3}]"), "[PT1H30M]");
}

#[test]
fn a_precision_does_not_cut_the_canonical_form() {
    let duration = duration("PT1H30M");
    assert_eq!(format!("{duration:.4}"), "PT1H30M");
    assert_eq!(format!("{duration:.0}"), "PT1H30M");
    assert_eq!(format!("[{duration:>9.4}]"), "[  PT1H30M]");
}

#[test]
fn core_durations_become_seconds() {
    let written = |duration: time::Duration| Duration::from(duration).to_string();
    assert_eq!(written(time::Duration::from_millis(90_500)), "PT90.5S");
    assert_eq!(written(time::Duration::from_secs(3_661)), "PT3661S");
    assert_eq!(written(time::Duration::ZERO), "PT0S");
    assert_eq!(written(time::Duration::from_nanos(1)), "PT0.000000001S");
    assert_eq!(written(time::Duration::MAX), "PT18446744073709551615.999999999S");
}

use core::time::Duration;
use pretty_assertions::assert_eq;
use tempora::{
    iso,
    utc_without_leap_seconds::{self, LengthError},
};

fn length(text: &str) -> Result<Duration, LengthError> {
    let duration: iso::Duration = text.parse().unwrap_or_else(|error| panic!("{text} does not read: {error}"));
    utc_without_leap_seconds::length(duration)
}

macro_rules! lengths {
    ($($name:ident: $text:expr => $length:expr;)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(length($text), $length);
            }
        )*
    };
}

lengths! {
    days_hours_minutes_and_a_fractional_second: "P2DT2H2M2.25S" => Ok(Duration::from_millis(180_122_250));
    weeks_last_seven_days: "P2W" => Ok(Duration::from_hours(14 * 24));
    a_fraction_of_a_week_lasts_its_share_of_seven_days: "P1.5W" => Ok(Duration::from_hours(252));
    a_fraction_of_a_day_lasts_its_share_of_86400_seconds: "P1.5D" => Ok(Duration::from_hours(36));
    a_fraction_of_an_hour_lasts_its_share_of_3600_seconds: "PT1.5H" => Ok(Duration::from_mins(90));
    hours_past_a_day_stay_hours: "PT36H" => Ok(Duration::from_hours(36));
    one_nanosecond: "PT0.000000001S" => Ok(Duration::from_nanos(1));
    a_tenth_of_a_nanosecond_is_too_fine: "PT0.0000000001S" => Err(LengthError::FinerThanNanosecond);
    trailing_zeros_past_a_nanosecond_are_no_fraction: "PT1.0000000000S" => Ok(Duration::from_secs(1));
    zero: "PT0S" => Ok(Duration::ZERO);
    zero_years_are_absent: "P0Y1D" => Ok(Duration::from_hours(24));
    months_have_no_length: "P1M" => Err(LengthError::CalendarMonths);
    years_have_no_length: "P1Y" => Err(LengthError::CalendarMonths);
    a_fraction_of_a_month_has_no_length: "P0.5M" => Err(LengthError::CalendarMonths);
    calendar_months_come_before_a_fraction_too_fine: "P1YT0.0000000001S" => Err(LengthError::CalendarMonths);
    the_most_days: "P213503982334601D" => Ok(Duration::from_hours(213_503_982_334_601 * 24));
    one_day_more_is_out_of_range: "P213503982334602D" => Err(LengthError::OutOfRange);
    the_longest_length: "PT18446744073709551615.999999999S" => Ok(Duration::MAX);
    one_second_more_is_out_of_range: "PT18446744073709551616S" => Err(LengthError::OutOfRange);
    a_fraction_too_fine_comes_before_the_range: "PT18446744073709551616.0000000001S" => Err(LengthError::FinerThanNanosecond);
    seconds_past_a_decimal_are_out_of_range: "P340282366920938463463374607431768211455W" => Err(LengthError::OutOfRange);
    a_fraction_of_weeks_past_a_decimal_is_out_of_range: "P34028236692093846346337460743176821145.5W" => Err(LengthError::OutOfRange);
}

#[test]
fn errors_say_why_there_is_no_length() {
    assert_eq!(
        LengthError::CalendarMonths.to_string(),
        "no fixed length: the duration has years or months, and a month lasts 28 to 31 days"
    );
    assert_eq!(
        LengthError::FinerThanNanosecond.to_string(),
        "finer than a nanosecond: the seconds have more than 9 fractional digits"
    );
    assert_eq!(
        LengthError::OutOfRange.to_string(),
        "length out of range: above 18446744073709551615.999999999 seconds"
    );
    assert_eq!(LengthError::Negative.to_string(), "negative duration: a core::time::Duration is non-negative");
}

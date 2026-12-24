use core::{fmt::Debug, str::FromStr};
use pretty_assertions::assert_eq;
use serde::{
    Deserialize,
    Serialize,
    de::{
        IntoDeserializer,
        value::{Error, StrDeserializer, U32Deserializer},
    },
};
use serde_json::Value;
use tempora::{
    Decimal,
    iso,
    xsd::{DayTimeDuration, Duration, YearMonthDuration},
};

fn assert_round_trip<V>(text: &str, written: &str)
where
    V: Serialize + for<'de> Deserialize<'de> + FromStr<Err: Debug> + PartialEq + Debug,
{
    let value: V = serde_json::from_str(&format!("\"{text}\"")).unwrap();
    assert_eq!(value, text.parse::<V>().unwrap());
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, format!("\"{written}\""));
    assert_eq!(serde_json::from_str::<V>(&json).unwrap(), value);
}

macro_rules! round_trips {
    ($($name:ident: $type:ty, $text:expr => $written:expr;)*) => {
        $(
            #[test]
            fn $name() {
                assert_round_trip::<$type>($text, $written);
            }
        )*
    };
}

round_trips! {
    iso_duration_is_written_canonically: iso::Duration, "P01DT0,50S" => "P1DT0.5S";
    iso_zero_is_written_pt0s: iso::Duration, "P0D" => "PT0S";
    iso_units_are_kept: iso::Duration, "PT90M" => "PT90M";
    xsd_duration_is_written_canonically: Duration, "-P9Y12M1DT24H01M1.0001S" => "-P10Y2DT1M1.0001S";
    xsd_negative_zero_is_written_pt0s: Duration, "-P0D" => "PT0S";
    day_time_duration_is_written_canonically: DayTimeDuration, "PT36H" => "P1DT12H";
    year_month_duration_is_written_canonically: YearMonthDuration, "P1Y14M" => "P2Y2M";
    year_month_zero_is_written_p0m: YearMonthDuration, "-P0Y" => "P0M";
    decimal_is_written_in_plain_notation: Decimal, "007.50" => "7.5";
    decimal_zero_is_written_0: Decimal, "0.000" => "0";
    longest_decimal_is_written_whole: Decimal, "0.00000000000000000000000000000000000001" => "0.00000000000000000000000000000000000001";
}

fn refusal<'de, V: Deserialize<'de> + Debug>(text: &'de str) -> String {
    let deserializer: StrDeserializer<'de, Error> = text.into_deserializer();
    V::deserialize(deserializer).unwrap_err().to_string()
}

#[test]
fn p_alone_is_refused_with_its_position() {
    let syntax = iso::Duration::parse_lexical("P").unwrap_err();
    assert_eq!(refusal::<iso::Duration>("P"), syntax.to_string());
    assert_eq!(refusal::<Duration>("P"), Duration::parse_lexical("P").unwrap_err().to_string());
}

#[test]
fn each_datatype_refuses_with_its_own_profile_and_position() {
    let syntax = DayTimeDuration::parse_lexical("P1Y").unwrap_err();
    assert_eq!(refusal::<DayTimeDuration>("P1Y"), syntax.to_string());
    let syntax = YearMonthDuration::parse_lexical("P1D").unwrap_err();
    assert_eq!(refusal::<YearMonthDuration>("P1D"), syntax.to_string());
}

#[test]
fn a_value_out_of_range_is_refused_with_its_error() {
    let error = "P18446744073709551616M".parse::<Duration>().unwrap_err();
    assert_eq!(refusal::<Duration>("P18446744073709551616M"), error.to_string());
}

#[test]
fn a_decimal_not_in_plain_notation_is_refused_with_its_error() {
    let error = "1,5".parse::<Decimal>().unwrap_err();
    assert_eq!(refusal::<Decimal>("1,5"), error.to_string());
}

#[test]
fn a_number_is_refused_naming_the_text_expected() {
    let deserializer: U32Deserializer<Error> = 1_u32.into_deserializer();
    let error = DayTimeDuration::deserialize(deserializer).unwrap_err();
    assert_eq!(error.to_string(), "invalid type: integer `1`, expected an xsd:dayTimeDuration");
    let deserializer: U32Deserializer<Error> = 1_u32.into_deserializer();
    let error = iso::Duration::deserialize(deserializer).unwrap_err();
    assert_eq!(error.to_string(), "invalid type: integer `1`, expected an ISO 8601 duration");
    let deserializer: U32Deserializer<Error> = 1_u32.into_deserializer();
    let error = Decimal::deserialize(deserializer).unwrap_err();
    assert_eq!(error.to_string(), "invalid type: integer `1`, expected a decimal in plain notation");
}

#[test]
fn an_escaped_string_is_read_from_its_transient_copy() {
    let json = r#""\u00501D""#;
    let value: iso::Duration = serde_json::from_str(json).unwrap();
    assert_eq!(value.to_string(), "P1D");
}

#[test]
fn an_owned_string_is_read() {
    let value: Duration = serde_json::from_value(Value::String("-PT36H".to_owned())).unwrap();
    assert_eq!(value.to_string(), "-P1DT12H");
}

#[test]
fn a_string_from_a_reader_is_read() {
    let value: YearMonthDuration = serde_json::from_reader(br#""P14M""#.as_slice()).unwrap();
    assert_eq!(value.to_string(), "P1Y2M");
}

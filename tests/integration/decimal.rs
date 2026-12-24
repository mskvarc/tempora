use crate::support::{decimal, hash};
use core::cmp::Ordering;
use pretty_assertions::assert_eq;
use tempora::{Decimal, DecimalOutOfRange, ParseDecimalError, Unit, iso};

fn read(number: &str) -> Result<Decimal, DecimalOutOfRange> {
    let text = format!("PT{number}S");
    iso::Duration::parse_lexical(&text)
        .unwrap()
        .element(Unit::Seconds)
        .unwrap()
        .number()
        .to_decimal()
}

macro_rules! reads {
    ($($name:ident: $number:expr => $mantissa:expr, $scale:expr, $written:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let value = read($number).unwrap();
                assert_eq!(value, decimal($mantissa, $scale));
                assert_eq!(value.to_string(), $written);
            }
        )*
    };
}

reads! {
    leading_and_trailing_zeros_dropped: "007.500" => 75, 1, "7.5";
    zero: "0" => 0, 0, "0";
    zero_with_fraction_zeros: "0.000" => 0, 0, "0";
    integer_zeros_kept: "1000" => 1000, 0, "1000";
    thirty_eight_nines: &"9".repeat(38) => 10_u128.pow(38) - 1, 0, "9".repeat(38);
    one_point_zero_and_forty_zeros: &format!("1.0{}", "0".repeat(40)) => 1, 0, "1";
    thirty_eight_fraction_digits: &format!("0.{}1", "0".repeat(37)) => 1, 38, format!("0.{}1", "0".repeat(37));
    every_digit_fractional: "0.25" => 25, 2, "0.25";
    largest_mantissa_at_the_largest_scale: "3.40282366920938463463374607431768211455" => u128::MAX, 38, "3.40282366920938463463374607431768211455";
    largest_one_digit: "9" => 9, 0, "9";
    smallest_two_digits: "10" => 10, 0, "10";
    largest_two_digits: "99" => 99, 0, "99";
    smallest_three_digits: "100" => 100, 0, "100";
    largest_three_digits: "999" => 999, 0, "999";
    largest_four_digits: "9999" => 9999, 0, "9999";
    smallest_five_digits: "10000" => 10_000, 0, "10000";
    largest_nineteen_digits: "9999999999999999999" => 9_999_999_999_999_999_999, 0, "9999999999999999999";
    smallest_twenty_digits: "10000000000000000000" => 10_000_000_000_000_000_000, 0, "10000000000000000000";
    leading_zeros_past_a_u128: &format!("{}1", "0".repeat(50)) => 1, 0, "1";
    largest_mantissa: "340282366920938463463374607431768211455" => u128::MAX, 0, "340282366920938463463374607431768211455";
    fraction_at_u64: "1844674407370955161.5" => u128::from(u64::MAX), 1, "1844674407370955161.5";
    fraction_past_u64: "1844674407370955161.6" => u128::from(u64::MAX) + 1, 1, "1844674407370955161.6";
}

#[test]
fn default_is_zero() {
    assert_eq!(Decimal::default(), Decimal::ZERO);
}

#[test]
fn equal_values_hash_alike() {
    assert_eq!(hash(&decimal(750, 2)), hash(&decimal(75, 1)));
}

macro_rules! out_of_range {
    ($($name:ident: $number:expr;)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(read($number), Err(DecimalOutOfRange));
            }
        )*
    };
}

out_of_range! {
    two_to_the_128: "340282366920938463463374607431768211456";
    thirty_nine_fraction_digits: &format!("0.{}1", "0".repeat(38));
    digits_past_the_mantissa: "34028236692093846346.3374607431768211456";
}

#[test]
fn new_drops_trailing_zeros_before_the_bound() {
    assert_eq!(Decimal::new(100, 40), Ok(decimal(1, 38)));
    assert_eq!(Decimal::new(1, 39), Err(DecimalOutOfRange));
    assert_eq!(Decimal::new(0, 200), Ok(Decimal::ZERO));
}

#[test]
fn mantissa_and_scale_rebuild_the_value() {
    let value = decimal(750, 2);
    assert_eq!((value.mantissa(), value.scale()), (75, 1));
    assert_eq!((Decimal::from_integer(3).mantissa(), Decimal::from_integer(3).scale()), (3, 0));
    assert_eq!((Decimal::ZERO.mantissa(), Decimal::ZERO.scale()), (0, 0));
    for value in [value, decimal(1, 38), Decimal::from_integer(u128::MAX), Decimal::ZERO] {
        assert_eq!(Decimal::new(value.mantissa(), value.scale()), Ok(value));
    }
}

#[test]
fn debug_writes_the_number() {
    assert_eq!(format!("{:?}", decimal(150, 2)), "1.5");
    assert_eq!(format!("{:?}", decimal(5, 38)), format!("0.{}5", "0".repeat(37)));
    assert_eq!(format!("{:?}", Decimal::ZERO), "0");
}

#[test]
fn integer_and_fractional_parts_split_the_value() {
    let value = decimal(125, 2);
    assert_eq!(value.integer_part(), 1);
    assert_eq!(value.fractional_part(), decimal(25, 2));
    assert!(!value.is_integer());
    assert_eq!(Decimal::from_integer(3).fractional_part(), Decimal::ZERO);
    assert!(Decimal::from_integer(3).is_integer());
    assert!(Decimal::ZERO.is_zero());
    assert!(!value.is_zero());
}

macro_rules! order {
    ($($name:ident: $left:expr, $right:expr => $ordering:ident;)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!($left.cmp(&$right), Ordering::$ordering);
                assert_eq!($right.cmp(&$left), Ordering::$ordering.reverse());
                assert_eq!($left.partial_cmp(&$right), Some(Ordering::$ordering));
            }
        )*
    };
}

order! {
    larger_mantissa_at_a_larger_scale_below_an_integer: decimal(15, 1), Decimal::from_integer(2) => Less;
    fractions_by_value: decimal(25, 2), decimal(3, 1) => Less;
    fraction_below_the_next_integer: decimal(999, 2), Decimal::from_integer(10) => Less;
    trailing_zero_equal: decimal(75, 1), decimal(750, 2) => Equal;
    largest_integer_above_smallest_fraction: Decimal::from_integer(10_u128.pow(38) - 1), decimal(1, 38) => Greater;
    one_scale_by_mantissa: decimal(15, 1), decimal(25, 1) => Less;
    integers_at_the_bound: Decimal::from_integer(u128::MAX - 1), Decimal::from_integer(u128::MAX) => Less;
    largest_mantissas_a_scale_apart: decimal(u128::MAX, 38), decimal(u128::MAX, 37) => Less;
    largest_integer_above_its_tenth: Decimal::from_integer(u128::MAX), decimal(u128::MAX, 1) => Greater;
}

#[test]
fn plain_notation_pads_as_an_integer_does() {
    let half = decimal(15, 1);
    assert_eq!(format!("[{half:>6}]"), "[   1.5]");
    assert_eq!(format!("[{half:<6}]"), "[1.5   ]");
    assert_eq!(format!("[{half:*^7}]"), "[**1.5**]");
    assert_eq!(format!("{half:06}"), "0001.5");
    assert_eq!(format!("{half:+}"), "+1.5");
    assert_eq!(format!("{half:.0}"), "1.5");
}

#[test]
fn plain_notation_reads_back() {
    for text in [
        "0",
        "1",
        "1.5",
        "0.25",
        "340282366920938463463374607431768211455",
        "0.00000000000000000000000000000000000001",
    ] {
        assert_eq!(text.parse::<Decimal>().map(|decimal| decimal.to_string()).as_deref(), Ok(text));
    }
    assert_eq!("007.50".parse(), Ok(decimal(75, 1)));
    assert_eq!("0.000".parse(), Ok(Decimal::ZERO));
}

#[test]
fn plain_notation_refuses_anything_else() {
    let position = |text: &str| match text.parse::<Decimal>() {
        Err(ParseDecimalError::Syntax { position }) => Some(position),
        Ok(_) | Err(ParseDecimalError::OutOfRange(_)) => None,
    };
    for (text, at) in [
        ("", 0),
        (".5", 0),
        ("5.", 2),
        ("1,5", 1),
        ("1.5x", 3),
        ("1.2.3", 3),
        ("-1", 0),
        ("+1", 0),
        ("1e3", 1),
        (" 1", 0),
        ("1é", 1),
    ] {
        assert_eq!(position(text), Some(at), "{text:?}");
    }
    let message = "1.".parse::<Decimal>().unwrap_err().to_string();
    assert_eq!(
        message,
        "not a decimal: expected digits, then optionally a full stop and digits; reading stopped at position 2"
    );
}

#[test]
fn tmp_5_two_runs_of_digits_make_a_decimal() {
    for (integer, fraction, expected) in [
        ("7", "", Decimal::from_integer(7)),
        ("007", "500", decimal(75, 1)),
        ("", "5", decimal(5, 1)),
        ("", "", Decimal::ZERO),
        ("1000", "", Decimal::from_integer(1000)),
        ("0", &format!("{}1", "0".repeat(37)), decimal(1, 38)),
        ("3", "40282366920938463463374607431768211455", decimal(u128::MAX, 38)),
        (&"0".repeat(300), &"0".repeat(300), Decimal::ZERO),
    ] {
        assert_eq!(Decimal::from_digits(integer, fraction), Ok(expected), "{integer:?} and {fraction:?}");
    }
}

#[test]
fn runs_of_digits_have_the_bound() {
    let fine = format!("{}1", "0".repeat(38));
    for (integer, fraction) in [
        ("340282366920938463463374607431768211456", ""),
        ("34028236692093846346", "3374607431768211456"),
        ("0", fine.as_str()),
        ("", &format!("{}1", "0".repeat(300))),
    ] {
        assert_eq!(
            Decimal::from_digits(integer, fraction),
            Err(ParseDecimalError::OutOfRange(DecimalOutOfRange)),
            "{integer:?} and {fraction:?}"
        );
    }
}

#[test]
fn runs_of_anything_but_digits_are_refused_where_they_stop() {
    for (integer, fraction, position) in [
        ("-1", "", 0),
        ("1.5", "", 1),
        ("12\u{e9}", "3", 2),
        ("12", "3e4", 4),
        ("", " 5", 1),
        ("1", "\u{661}", 2),
        ("1x", "y", 1),
        (&"9".repeat(60), "x", 61),
    ] {
        assert_eq!(
            Decimal::from_digits(integer, fraction),
            Err(ParseDecimalError::Syntax { position }),
            "{integer:?} and {fraction:?}"
        );
    }
}

#[test]
fn plain_notation_has_the_bound() {
    let wide = "340282366920938463463374607431768211456";
    assert_eq!(wide.parse::<Decimal>(), Err(ParseDecimalError::OutOfRange(DecimalOutOfRange)));
    assert_eq!(
        format!("0.{}1", "0".repeat(38)).parse::<Decimal>(),
        Err(ParseDecimalError::OutOfRange(DecimalOutOfRange))
    );
    assert_eq!(format!("1.{}", "0".repeat(60)).parse(), Ok(Decimal::from_integer(1)));
    assert_eq!(
        DecimalOutOfRange.to_string(),
        "number out of range: its digits exceed 2^128 - 1 or it has more than 38 fractional digits"
    );
    assert_eq!(ParseDecimalError::OutOfRange(DecimalOutOfRange).to_string(), DecimalOutOfRange.to_string());
}

#[test]
fn unsigned_integers_convert() {
    assert_eq!(Decimal::from(7_u8), Decimal::from_integer(7));
    assert_eq!(Decimal::from(u16::MAX), Decimal::from_integer(u128::from(u16::MAX)));
    assert_eq!(Decimal::from(u32::MAX), Decimal::from_integer(u128::from(u32::MAX)));
    assert_eq!(Decimal::from(u64::MAX), Decimal::from_integer(u128::from(u64::MAX)));
    assert_eq!(Decimal::from(u128::MAX), Decimal::from_integer(u128::MAX));
}

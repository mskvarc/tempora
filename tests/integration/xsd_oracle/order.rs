use crate::support::{decimal, random::Rng};
use core::{array, cmp::Ordering};
use jiff::{Span, civil::date};
use pretty_assertions::assert_eq;
use tempora::{
    Decimal,
    Sign,
    xsd::{DayTimeDuration, Duration, YearMonthDuration},
};

const MONTHS: [u64; 8] = [0, 1, 2, 11, 12, 13, 4_800, 4_000_000_000];

const DAYS: [u128; 12] = [0, 1, 27, 28, 30, 31, 59, 365, 366, 146_096, 146_097, 146_098];

fn random_value_near_the_order_boundaries(rng: &mut Rng) -> Duration {
    let sign = rng.sign();
    let months = MONTHS[rng.below(MONTHS.len())];
    let seconds = DAYS[rng.below(DAYS.len())] * 86_400 + [0, 1, 86_399][rng.below(3)];
    let tenths = seconds * 10 + u128::try_from(rng.below(3)).unwrap() * 5;
    Duration::new(sign, months, decimal(tenths, 1))
}

fn corpus() -> Vec<Duration> {
    let mut rng = Rng(0xbb67_ae85_84ca_a73b);
    (0..2_000).map(|_| random_value_near_the_order_boundaries(&mut rng)).collect()
}

const REFERENCES: [(i16, i8); 4] = [(1696, 9), (1697, 2), (1903, 3), (1903, 7)];

fn reaches(value: &Duration) -> Option<[i128; 4]> {
    let seconds = value.seconds();
    assert!(seconds.scale() <= 1, "{value} has more than one fractional digit");
    let tenths = i128::try_from(seconds.mantissa() * if seconds.is_integer() { 10 } else { 1 }).unwrap();
    let months = i64::try_from(value.months()).unwrap();
    let (months, tenths) = match value.sign() {
        Sign::Positive => (months, tenths),
        Sign::Negative => (-months, -tenths),
    };
    let span = Span::new().try_months(months).ok()?;
    let mut reached = [0; 4];
    for (reach, (year, month)) in reached.iter_mut().zip(REFERENCES) {
        let start = date(year, month, 1);
        let days = start.until(start.checked_add(span).ok()?).unwrap().get_days();
        *reach = i128::from(days) * 864_000 + tenths;
    }
    Some(reached)
}

#[test]
fn order_is_the_order_of_the_instants_reached() {
    let values: Vec<(Duration, [i128; 4])> = corpus()
        .into_iter()
        .filter_map(|value| reaches(&value).map(|reached| (value, reached)))
        .collect();
    assert!(values.len() > 1_500, "only {} values within jiff's months", values.len());
    for (left, left_reached) in &values {
        for (right, right_reached) in &values {
            assert_order((left, left_reached), (right, right_reached));
        }
    }
}

fn assert_order((left, left_reached): (&Duration, &[i128; 4]), (right, right_reached): (&Duration, &[i128; 4])) {
    let [first, rest @ ..]: [Ordering; 4] = array::from_fn(|index| left_reached[index].cmp(&right_reached[index]));
    let expected = if left == right {
        Some(Ordering::Equal)
    } else {
        (first != Ordering::Equal && rest.iter().all(|&ordering| ordering == first)).then_some(first)
    };
    assert_eq!(left.partial_cmp(right), expected, "{left} against {right}");
}

// The days of timeOnTimeline (XSD 1.1 Part 2 E.3.4) for the first of a month.
fn days_on_timeline(year: i128, month: i128) -> i128 {
    let february = if year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0) {
        29
    } else {
        28
    };
    let days_in_month = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let before = year - 1;
    let months_before = usize::try_from(month - 1).unwrap();
    365 * before + before.div_euclid(400) - before.div_euclid(100) + before.div_euclid(4) + days_in_month[..months_before].iter().sum::<i128>()
}

fn seconds_reached(sign: Sign, months: u64, seconds: u128) -> [i128; 4] {
    let direction = if sign == Sign::Negative { -1 } else { 1 };
    REFERENCES.map(|(year, month)| {
        let (year, month) = (i128::from(year), i128::from(month));
        let end = year * 12 + month - 1 + direction * i128::from(months);
        let days = days_on_timeline(end.div_euclid(12), end.rem_euclid(12) + 1) - days_on_timeline(year, month);
        days * 86_400 + direction * i128::try_from(seconds).unwrap()
    })
}

#[test]
fn tmp_3_months_up_to_the_bound_have_the_order_of_the_instants_reached() {
    let bound = u64::MAX;
    let mut values = vec![(0, 0), (0, 1 << 126), (bound, 1 << 126)];
    for months in [1, 13, 4_799, 4_800, 4_801, 1 << 32, 1 << 63, bound - 4_800, bound - 15, bound - 1, bound] {
        values.extend([(months, 0), (months, 1), (months - 1, 31 * 86_400)]);
        for reached in [Sign::Positive, Sign::Negative].map(|sign| seconds_reached(sign, months, 0)).as_flattened() {
            let seconds = reached.unsigned_abs();
            values.extend([(0, seconds - 1), (0, seconds), (0, seconds + 1)]);
        }
    }
    let values: Vec<(Duration, [i128; 4])> = values
        .into_iter()
        .flat_map(|(months, seconds)| {
            [Sign::Positive, Sign::Negative].map(|sign| {
                let value = Duration::new(sign, months, Decimal::from_integer(seconds));
                (value, seconds_reached(sign, months, seconds))
            })
        })
        .collect();
    let mut incomparable = 0;
    for (left, left_reached) in &values {
        for (right, right_reached) in &values {
            assert_order((left, left_reached), (right, right_reached));
            incomparable += usize::from(left.partial_cmp(right).is_none());
        }
    }
    assert!(incomparable > 100, "only {incomparable} pairs are incomparable");
}

#[test]
fn equality_agrees_with_the_order_and_the_order_reverses() {
    let values = corpus();
    let mut incomparable = 0;
    for (index, left) in values.iter().enumerate() {
        for right in &values[index..] {
            let ordering = left.partial_cmp(right);
            assert_eq!(ordering == Some(Ordering::Equal), left == right, "{left} against {right}");
            assert_eq!(right.partial_cmp(left), ordering.map(Ordering::reverse), "{right} against {left}");
            incomparable += usize::from(ordering.is_none());
        }
    }
    assert!(incomparable > 0, "every pair compares");
}

#[test]
fn order_is_transitive() {
    let values = corpus();
    let mut rng = Rng(0x3c6e_f372_fe94_f82b);
    let mut chains = 0;
    while chains < 2_000 {
        let [first, second, third] = [0; 3].map(|_| values[rng.below(values.len())]);
        let (Some(low), Some(high)) = (first.partial_cmp(&second), second.partial_cmp(&third)) else {
            continue;
        };
        if low == high || low == Ordering::Equal || high == Ordering::Equal {
            let expected = if low == Ordering::Equal { high } else { low };
            assert_eq!(first.partial_cmp(&third), Some(expected), "{first}, {second}, {third}");
            chains += 1;
        }
    }
}

#[test]
fn derived_datatypes_compare_totally_and_as_duration() {
    let values = corpus();
    let day_times: Vec<DayTimeDuration> = values.iter().map(|value| DayTimeDuration::new(value.sign(), value.seconds())).collect();
    let year_months: Vec<YearMonthDuration> = values.iter().map(|value| YearMonthDuration::new(value.sign(), value.months())).collect();
    for index in 0..values.len() {
        let next = (index + 1) % values.len();
        let (left, right) = (day_times[index], day_times[next]);
        assert_eq!(
            Some(left.cmp(&right)),
            Duration::from(left).partial_cmp(&Duration::from(right)),
            "{left} against {right}"
        );
        assert_eq!(left.cmp(&right), right.cmp(&left).reverse());
        let (left, right) = (year_months[index], year_months[next]);
        assert_eq!(
            Some(left.cmp(&right)),
            Duration::from(left).partial_cmp(&Duration::from(right)),
            "{left} against {right}"
        );
        assert_eq!(left.cmp(&right), right.cmp(&left).reverse());
    }
    let tenths = |value: &DayTimeDuration| {
        let seconds = value.seconds();
        let tenths = i128::try_from(seconds.mantissa() * if seconds.is_integer() { 10 } else { 1 }).unwrap();
        if value.sign() == Sign::Negative { -tenths } else { tenths }
    };
    let months = |value: &YearMonthDuration| {
        let months = i128::from(value.months());
        if value.sign() == Sign::Negative { -months } else { months }
    };
    let mut day_times = day_times;
    day_times.sort();
    assert!(day_times.windows(2).all(|pair| tenths(&pair[0]) <= tenths(&pair[1])));
    let mut year_months = year_months;
    year_months.sort();
    assert!(year_months.windows(2).all(|pair| months(&pair[0]) <= months(&pair[1])));
}

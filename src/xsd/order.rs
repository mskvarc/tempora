use crate::{
    decimal::Decimal,
    sign::Sign,
    utc_without_leap_seconds::SECONDS_PER_DAY,
    xsd::{day_time_duration::DayTimeDuration, duration::Duration, year_month_duration::YearMonthDuration},
};
use core::cmp::Ordering;

const REFERENCES: [(i64, i64); 4] = [(1696, 9), (1697, 2), (1903, 3), (1903, 7)];

const fn days_to_month(year: i64, month: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Reach {
    carry: bool,
    whole: u128,
    fraction: Decimal,
}

impl Reach {
    fn of((year, month): (i64, i64), duration: &Duration) -> Reach {
        let months = i64::from(duration.months());
        let shift = match duration.sign() {
            Sign::Positive => months,
            Sign::Negative => -months,
        };
        let end = year * 12 + month - 1 + shift;
        let days = days_to_month(end.div_euclid(12), end.rem_euclid(12) + 1).abs_diff(days_to_month(year, month));
        let (whole, carry) = (u128::from(days) * SECONDS_PER_DAY).overflowing_add(duration.seconds().integer_part());
        Reach {
            carry,
            whole,
            fraction: duration.seconds().fractional_part(),
        }
    }
}

const fn against_zero(sign: Sign, zero: bool) -> Ordering {
    match (zero, sign) {
        (true, Sign::Positive | Sign::Negative) => Ordering::Equal,
        (false, Sign::Positive) => Ordering::Greater,
        (false, Sign::Negative) => Ordering::Less,
    }
}

fn signed_order<T: Ord + Copy>(left: (Ordering, T), right: (Ordering, T)) -> Ordering {
    left.0.cmp(&right.0).then_with(|| match left.0 {
        Ordering::Less => right.1.cmp(&left.1),
        Ordering::Equal => Ordering::Equal,
        Ordering::Greater => left.1.cmp(&right.1),
    })
}

impl PartialOrd for Duration {
    fn partial_cmp(&self, other: &Duration) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }
        let side = against_zero(self.sign(), self.is_zero());
        let other_side = against_zero(other.sign(), other.is_zero());
        if side != other_side {
            return Some(side.cmp(&other_side));
        }
        let magnitude = match (self.months().cmp(&other.months()), self.seconds().cmp(&other.seconds())) {
            (months, Ordering::Equal) => months,
            (Ordering::Equal, seconds) => seconds,
            (months, seconds) if months == seconds => months,
            (Ordering::Less | Ordering::Greater, Ordering::Less | Ordering::Greater) => reached_order(self, other)?,
        };
        Some(if side == Ordering::Less { magnitude.reverse() } else { magnitude })
    }
}

fn reached_order(left: &Duration, right: &Duration) -> Option<Ordering> {
    let [first, rest @ ..] = REFERENCES.map(|reference| Reach::of(reference, left).cmp(&Reach::of(reference, right)));
    (first != Ordering::Equal && rest.iter().all(|&ordering| ordering == first)).then_some(first)
}

impl Ord for DayTimeDuration {
    fn cmp(&self, other: &DayTimeDuration) -> Ordering {
        signed_order(
            (against_zero(self.sign(), self.is_zero()), self.seconds()),
            (against_zero(other.sign(), other.is_zero()), other.seconds()),
        )
    }
}

impl PartialOrd for DayTimeDuration {
    fn partial_cmp(&self, other: &DayTimeDuration) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for YearMonthDuration {
    fn cmp(&self, other: &YearMonthDuration) -> Ordering {
        signed_order(
            (against_zero(self.sign(), self.is_zero()), self.months()),
            (against_zero(other.sign(), other.is_zero()), other.months()),
        )
    }
}

impl PartialOrd for YearMonthDuration {
    fn partial_cmp(&self, other: &YearMonthDuration) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

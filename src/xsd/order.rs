use crate::{
    decimal::Decimal,
    sign::Sign,
    utc_without_leap_seconds::SECONDS_PER_DAY,
    xsd::{day_time_duration::DayTimeDuration, duration::Duration, year_month_duration::YearMonthDuration},
};
use core::cmp::Ordering;

const REFERENCES: [(u64, u64); 4] = [(1696, 9), (1697, 2), (1903, 3), (1903, 7)];

const MONTHS_PER_CYCLE: u64 = 4_800;

const DAYS_PER_CYCLE: u128 = 146_097;

const fn days_to_month(year: u64, month: u64) -> u64 {
    let year = if month <= 2 { year - 1 } else { year };
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5;
    year * 365 + year / 4 - year / 100 + year / 400 + day_of_year
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Reach {
    carry: bool,
    whole: u128,
    fraction: Decimal,
}

impl Reach {
    fn of((year, month): (u64, u64), duration: &Duration) -> Reach {
        // Every 400 Gregorian years have the same number of days, so whole cycles need no reference date. The months left
        // are fewer than 4,800, which takes no reference date below year 1296.
        let (cycles, months) = (duration.months() / MONTHS_PER_CYCLE, duration.months() % MONTHS_PER_CYCLE);
        let start = year * 12 + month - 1;
        let end = match duration.sign() {
            Sign::Positive => start + months,
            Sign::Negative => start - months,
        };
        let days = days_to_month(end / 12, end % 12 + 1).abs_diff(days_to_month(year, month));
        let days = u128::from(cycles) * DAYS_PER_CYCLE + u128::from(days);
        let (whole, carry) = (days * SECONDS_PER_DAY).overflowing_add(duration.seconds().integer_part());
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

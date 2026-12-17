use core::fmt;

pub(crate) const MONTHS_PER_YEAR: u128 = 12;

pub(crate) const DAYS_PER_WEEK: u128 = 7;

/// A time scale unit, in the order ISO 8601 writes the units. `Display` writes the plural name, such as `months`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Unit {
    /// Calendar years, designator `Y`.
    Years,
    /// Calendar months, designator `M` before the time designator `T`.
    Months,
    /// Calendar weeks of the week calendar, designator `W`. A duration in weeks has no other component.
    Weeks,
    /// Calendar days, designator `D`.
    Days,
    /// Clock hours, designator `H`.
    Hours,
    /// Clock minutes, designator `M` after the time designator `T`.
    Minutes,
    /// Clock seconds, designator `S`.
    Seconds,
}

/// The time scale a unit belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeScale {
    /// Years, months and days of the Gregorian calendar, and weeks of the week calendar.
    Calendar,
    /// Hours, minutes and seconds of the 24-hour clock.
    Clock,
}

impl Unit {
    /// Every unit, in written order.
    pub const ALL: [Unit; 7] = [Unit::Years, Unit::Months, Unit::Weeks, Unit::Days, Unit::Hours, Unit::Minutes, Unit::Seconds];

    /// The time scale the unit belongs to.
    #[must_use]
    pub const fn time_scale(self) -> TimeScale {
        match self {
            Unit::Years | Unit::Months | Unit::Weeks | Unit::Days => TimeScale::Calendar,
            Unit::Hours | Unit::Minutes | Unit::Seconds => TimeScale::Clock,
        }
    }

    /// The designator written after the unit's number. Months and minutes share `M`, and the time designator `T` tells
    /// them apart.
    #[must_use]
    pub const fn designator(self) -> char {
        match self {
            Unit::Years => 'Y',
            Unit::Months | Unit::Minutes => 'M',
            Unit::Weeks => 'W',
            Unit::Days => 'D',
            Unit::Hours => 'H',
            Unit::Seconds => 'S',
        }
    }

    pub(crate) const fn is_on(self, scale: TimeScale) -> bool {
        matches!(
            (self.time_scale(), scale),
            (TimeScale::Calendar, TimeScale::Calendar) | (TimeScale::Clock, TimeScale::Clock)
        )
    }

    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Unit::Years => "years",
            Unit::Months => "months",
            Unit::Weeks => "weeks",
            Unit::Days => "days",
            Unit::Hours => "hours",
            Unit::Minutes => "minutes",
            Unit::Seconds => "seconds",
        })
    }
}

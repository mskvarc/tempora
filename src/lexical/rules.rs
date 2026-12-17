use crate::{
    lexical::{
        DecimalSign,
        Profile,
        error::{Expected, Token},
    },
    unit::{TimeScale, Unit},
};

#[derive(Clone, Copy)]
pub(super) struct UnitSet(u8);

impl UnitSet {
    pub(super) const ALL: UnitSet = UnitSet((1 << Unit::ALL.len()) - 1);

    const fn of(units: &[Unit]) -> UnitSet {
        let mut bits = 0;
        let mut index = 0;
        while index < units.len() {
            bits |= UnitSet::bit(units[index]);
            index += 1;
        }
        UnitSet(bits)
    }

    pub(super) const fn contains(self, unit: Unit) -> bool {
        self.0 & UnitSet::bit(unit) != 0
    }

    pub(super) const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(super) const fn intersection(self, other: UnitSet) -> UnitSet {
        UnitSet(self.0 & other.0)
    }

    pub(super) const fn after(self, unit: Unit) -> UnitSet {
        UnitSet(self.0 & !((UnitSet::bit(unit) << 1) - 1))
    }

    pub(super) const fn without(self, unit: Unit) -> UnitSet {
        UnitSet(self.0 & !UnitSet::bit(unit))
    }

    pub(super) const fn of_scale(self, scale: TimeScale) -> UnitSet {
        let mut set = self;
        let mut index = 0;
        while index < Unit::ALL.len() {
            let unit = Unit::ALL[index];
            if !unit.is_on(scale) {
                set = set.without(unit);
            }
            index += 1;
        }
        set
    }

    pub(super) const fn designated(self, designator: char) -> Option<Unit> {
        let unit = match designator {
            'Y' => Unit::Years,
            'M' if self.contains(Unit::Months) => Unit::Months,
            'M' => Unit::Minutes,
            'W' => Unit::Weeks,
            'D' => Unit::Days,
            'H' => Unit::Hours,
            'S' => Unit::Seconds,
            _ => return None,
        };
        if self.contains(unit) { Some(unit) } else { None }
    }

    const fn bit(unit: Unit) -> u8 {
        1 << unit.index()
    }
}

pub(crate) trait Profiled {
    const RULES: Rules;

    const PROFILE: Profile = Self::RULES.profile;
}

pub(crate) struct Rules {
    pub(super) profile: Profile,
    pub(super) minus: bool,
    pub(super) units: UnitSet,
    pub(super) fractions: UnitSet,
    decimal_signs: &'static [DecimalSign],
    pub(super) empty_digits: bool,
}

impl Rules {
    pub(crate) const ISO_8601: Rules = Rules {
        profile: Profile::Iso8601,
        minus: false,
        units: UnitSet::ALL,
        fractions: UnitSet::ALL,
        decimal_signs: &[DecimalSign::Comma, DecimalSign::FullStop],
        empty_digits: false,
    };

    pub(crate) const XSD_DURATION: Rules = Rules {
        profile: Profile::XsdDuration,
        minus: true,
        units: UnitSet::ALL.without(Unit::Weeks),
        fractions: UnitSet::of(&[Unit::Seconds]),
        decimal_signs: &[DecimalSign::FullStop],
        empty_digits: true,
    };

    pub(crate) const XSD_DAY_TIME_DURATION: Rules = Rules {
        profile: Profile::XsdDayTimeDuration,
        units: UnitSet::of(&[Unit::Days, Unit::Hours, Unit::Minutes, Unit::Seconds]),
        ..Rules::XSD_DURATION
    };

    pub(crate) const XSD_YEAR_MONTH_DURATION: Rules = Rules {
        profile: Profile::XsdYearMonthDuration,
        units: UnitSet::of(&[Unit::Years, Unit::Months]),
        ..Rules::XSD_DURATION
    };

    pub(super) const fn decimal_sign_tokens(&self) -> Expected {
        let mut expected = Expected::NONE;
        let mut index = 0;
        while index < self.decimal_signs.len() {
            expected = expected.with(Token::DecimalSign(self.decimal_signs[index]));
            index += 1;
        }
        expected
    }

    pub(super) fn decimal_sign(&self, character: char) -> Option<DecimalSign> {
        let sign = match character {
            ',' => DecimalSign::Comma,
            '.' => DecimalSign::FullStop,
            _ => return None,
        };
        self.decimal_signs.contains(&sign).then_some(sign)
    }
}

use crate::decimal::{Decimal, wide::Wide};

impl Decimal {
    pub(crate) fn checked_add(self, other: Decimal) -> Option<Decimal> {
        if other.is_zero() {
            return Some(self);
        }
        if self.is_zero() {
            return Some(other);
        }
        if self.scale == other.scale
            && let Some(sum) = self.mantissa.checked_add(other.mantissa)
        {
            return Decimal::new(sum, self.scale).ok();
        }
        let scale = self.scale.max(other.scale);
        Wide::at_scale(self, scale).checked_add(Wide::at_scale(other, scale))?.to_decimal(scale)
    }

    pub(crate) fn checked_mul_integer(self, factor: u128) -> Option<Decimal> {
        if self.is_zero() || factor == 0 {
            return Some(Decimal::ZERO);
        }
        match self.mantissa.checked_mul(factor) {
            Some(product) => Decimal::new(product, self.scale).ok(),
            None => Wide::product(self.mantissa, factor).to_decimal(self.scale),
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::decimal::Decimal;

    const HALF_PAST_THE_BOUND: u128 = 170_141_183_460_469_231_731_687_303_715_884_105_735;

    fn decimal(mantissa: u128, scale: u8) -> Decimal {
        Decimal::new(mantissa, scale).unwrap()
    }

    macro_rules! arithmetic {
        ($($name:ident: $result:expr => $expected:expr;)*) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!($result, $expected);
                }
            )*
        };
    }

    arithmetic! {
        add_fractions: decimal(5, 1).checked_add(decimal(25, 2)) => Some(decimal(75, 2));
        add_to_an_integer: decimal(5, 1).checked_add(decimal(5, 1)) => Some(Decimal::from_integer(1));
        multiply_a_fraction: decimal(5, 1).checked_mul_integer(30) => Some(Decimal::from_integer(15));
        add_past_the_bound: Decimal::from_integer(u128::MAX).checked_add(Decimal::from_integer(1)) => None;
        multiply_past_the_bound: Decimal::from_integer(u128::MAX).checked_mul_integer(2) => None;
        add_through_the_bound_to_a_shorter_result: decimal(HALF_PAST_THE_BOUND, 1).checked_add(decimal(HALF_PAST_THE_BOUND, 1))
            => Some(Decimal::from_integer(34_028_236_692_093_846_346_337_460_743_176_821_147));
        multiply_through_the_bound_to_a_shorter_result: decimal(HALF_PAST_THE_BOUND, 1).checked_mul_integer(2)
            => Some(Decimal::from_integer(34_028_236_692_093_846_346_337_460_743_176_821_147));
        add_through_the_bound_to_a_result_still_past_it: decimal(u128::MAX, 1).checked_add(decimal(1, 1)) => None;
        add_through_the_bound_to_an_integer: decimal(u128::MAX, 1).checked_add(decimal(5, 1))
            => Some(Decimal::from_integer(34_028_236_692_093_846_346_337_460_743_176_821_146));
        multiply_by_zero: decimal(u128::MAX, 1).checked_mul_integer(0) => Some(Decimal::ZERO);
        multiply_across_both_halves_to_an_integer: decimal(5_u128.pow(28), 28).checked_mul_integer((1 << 68) + (1 << 28))
            => Some(Decimal::from_integer((1 << 40) + 1));
        multiply_past_ten_times_two_to_the_192_to_an_integer: decimal(5_u128.pow(38), 38).checked_mul_integer(2_748_779_069_440_000_000_000_274_877_906_944)
            => Some(Decimal::from_integer(10_000_000_000_000_000_000_001));
    }
}

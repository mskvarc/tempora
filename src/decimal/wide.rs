use crate::decimal::{Decimal, POWERS_OF_TEN};

const LOW_HALF: u128 = u64::MAX as u128;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Wide {
    high: u128,
    low: u128,
}

impl Wide {
    pub(super) const fn product(left: u128, right: u128) -> Wide {
        let (left_high, left_low) = (left >> 64, left & LOW_HALF);
        let (right_high, right_low) = (right >> 64, right & LOW_HALF);
        let low_low = left_low * right_low;
        let low_high = left_low * right_high;
        let high_low = left_high * right_low;
        // Below 3 × 2^64, so the sum of the three middle terms cannot overflow.
        let middle = (low_low >> 64) + (low_high & LOW_HALF) + (high_low & LOW_HALF);
        Wide {
            high: left_high * right_high + (low_high >> 64) + (high_low >> 64) + (middle >> 64),
            low: (low_low & LOW_HALF) | (middle << 64),
        }
    }

    pub(super) fn at_scale(decimal: Decimal, scale: u8) -> Wide {
        Wide::product(decimal.mantissa, POWERS_OF_TEN[usize::from(scale - decimal.scale)])
    }

    pub(super) fn checked_add(self, other: Wide) -> Option<Wide> {
        let (low, carry) = self.low.overflowing_add(other.low);
        let high = self.high.checked_add(other.high)?.checked_add(u128::from(carry))?;
        Some(Wide { high, low })
    }

    const fn div_rem_ten(self) -> (Wide, u128) {
        let limbs = [self.high >> 64, self.high & LOW_HALF, self.low >> 64, self.low & LOW_HALF];
        let mut quotient = [0; 4];
        let mut remainder = 0;
        let mut index = 0;
        while index < limbs.len() {
            let current = (remainder << 64) | limbs[index];
            quotient[index] = current / 10;
            remainder = current % 10;
            index += 1;
        }
        let wide = Wide {
            high: (quotient[0] << 64) | quotient[1],
            low: (quotient[2] << 64) | quotient[3],
        };
        (wide, remainder)
    }

    pub(super) fn to_decimal(self, mut scale: u8) -> Option<Decimal> {
        let mut wide = self;
        while wide.high != 0 && scale > 0 {
            let (quotient, remainder) = wide.div_rem_ten();
            if remainder != 0 {
                return None;
            }
            wide = quotient;
            scale -= 1;
        }
        if wide.high == 0 { Decimal::new(wide.low, scale).ok() } else { None }
    }
}

mod arithmetic;
mod display;
mod parse;
mod wide;

pub use parse::ParseDecimalError;
pub(crate) use parse::{integer_from_digits, leading_digits};

use crate::decimal::wide::Wide;
use core::{cmp::Ordering, error::Error, fmt};

const MAX_SCALE: u8 = 38;

const POWERS_OF_TEN: [u128; MAX_SCALE as usize + 1] = {
    let mut powers = [1; MAX_SCALE as usize + 1];
    let mut exponent = 1;
    while exponent < powers.len() {
        powers[exponent] = powers[exponent - 1] * 10;
        exponent += 1;
    }
    powers
};

/// An exact, non-negative decimal of at most 38 fractional digits. Its digits, read as one integer, fit in a `u128`.
///
/// Trailing fractional zeros are dropped, so `7.50` equals `7.5`. `FromStr` reads digits, then optionally a full stop
/// and more digits, and `Display` writes the same plain notation.
///
/// ```
/// use tempora::Decimal;
///
/// let half = Decimal::new(5, 1)?;
/// assert_eq!(half.to_string(), "0.5");
/// assert_eq!(Decimal::new(50, 2)?, half);
/// assert_eq!("007.50".parse::<Decimal>()?, Decimal::new(75, 1)?);
/// assert!(half < Decimal::from_integer(1));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Decimal {
    mantissa: u128,
    scale: u8,
}

/// A number with more than 38 fractional digits, or with digits that do not fit in a `u128`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecimalOutOfRange;

impl fmt::Display for DecimalOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("number out of range: its digits exceed 2^128 - 1 or it has more than 38 fractional digits")
    }
}

impl Error for DecimalOutOfRange {}

impl Decimal {
    /// Zero.
    pub const ZERO: Decimal = Decimal { mantissa: 0, scale: 0 };

    /// The decimal `mantissa / 10^scale`. Trailing fractional zeros do not count toward the bound, so
    /// `Decimal::new(100, 40)` succeeds.
    ///
    /// # Errors
    ///
    /// [`DecimalOutOfRange`] when more than 38 fractional digits remain.
    pub const fn new(mantissa: u128, scale: u8) -> Result<Decimal, DecimalOutOfRange> {
        let Decimal { mantissa, scale } = Decimal::without_trailing_zeros(mantissa, scale);
        Decimal::from_normal_form(mantissa, scale)
    }

    /// The integer `value`.
    #[must_use]
    pub const fn from_integer(value: u128) -> Decimal {
        Decimal { mantissa: value, scale: 0 }
    }

    /// The digits as one integer, without trailing fractional zeros. `7.50` gives 75.
    #[must_use]
    pub const fn mantissa(self) -> u128 {
        self.mantissa
    }

    /// The number of fractional digits, without trailing zeros. `7.50` gives 1.
    #[must_use]
    pub const fn scale(self) -> u8 {
        self.scale
    }

    /// The integer part. `1.25` gives 1.
    #[must_use]
    pub const fn integer_part(self) -> u128 {
        if self.scale == 0 {
            self.mantissa
        } else {
            self.mantissa / POWERS_OF_TEN[self.scale as usize]
        }
    }

    /// The fractional part. `1.25` gives `0.25`.
    #[must_use]
    pub const fn fractional_part(self) -> Decimal {
        if self.scale == 0 {
            return Decimal::ZERO;
        }
        Decimal {
            mantissa: self.mantissa % POWERS_OF_TEN[self.scale as usize],
            scale: self.scale,
        }
    }

    /// Whether the decimal has no fractional digits.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.scale == 0
    }

    /// Whether the decimal is zero.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.mantissa == 0
    }

    pub(crate) const fn from_fixed_point<const SCALE: u8>(mantissa: u128) -> Decimal {
        const { assert!(SCALE <= MAX_SCALE, "a decimal holds at most 38 fractional digits") };
        Decimal::without_trailing_zeros(mantissa, SCALE)
    }

    pub(crate) const fn rem_integer(self, divisor: u128) -> Decimal {
        Decimal {
            mantissa: self.integer_part() % divisor * POWERS_OF_TEN[self.scale as usize] + self.fractional_part().mantissa,
            scale: self.scale,
        }
    }

    pub(crate) const fn fraction_at_scale<const SCALE: u8>(self) -> Option<u128> {
        const { assert!(SCALE <= MAX_SCALE, "a decimal holds at most 38 fractional digits") };
        if SCALE < self.scale {
            None
        } else {
            Some(self.fractional_part().mantissa * POWERS_OF_TEN[(SCALE - self.scale) as usize])
        }
    }

    const fn from_normal_form(mantissa: u128, scale: u8) -> Result<Decimal, DecimalOutOfRange> {
        if scale > MAX_SCALE {
            Err(DecimalOutOfRange)
        } else {
            Ok(Decimal { mantissa, scale })
        }
    }

    const fn without_trailing_zeros(mut mantissa: u128, mut scale: u8) -> Decimal {
        if mantissa == 0 {
            return Decimal::ZERO;
        }
        while scale > 0 && mantissa.is_multiple_of(10) {
            mantissa /= 10;
            scale -= 1;
        }
        Decimal { mantissa, scale }
    }
}

macro_rules! from_unsigned {
    ($($integer:ty),*) => {
        $(
            impl From<$integer> for Decimal {
                fn from(value: $integer) -> Decimal {
                    Decimal::from_integer(u128::from(value))
                }
            }
        )*
    };
}

from_unsigned!(u8, u16, u32, u64);

impl From<u128> for Decimal {
    fn from(value: u128) -> Decimal {
        Decimal::from_integer(value)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Decimal) -> Ordering {
        if self.scale == other.scale {
            return self.mantissa.cmp(&other.mantissa);
        }
        let scale = self.scale.max(other.scale);
        Wide::at_scale(*self, scale).cmp(&Wide::at_scale(*other, scale))
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Decimal) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

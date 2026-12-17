use crate::{
    decimal::Decimal,
    text::{Plain, Text},
};
use core::fmt;

const ZEROS: &str = "0000000000000000000000000000000000000";

impl Decimal {
    #[inline]
    pub(crate) fn push_to<const N: usize>(self, text: &mut Text<N>) -> fmt::Result {
        if self.scale == 0 {
            text.push_integer(self.mantissa)
        } else {
            self.push_fraction_to(text)
        }
    }

    #[inline]
    fn push_fraction_to<const N: usize>(self, text: &mut Text<N>) -> fmt::Result {
        let mut buffer = itoa::Buffer::new();
        let digits = match u64::try_from(self.mantissa) {
            Ok(small) => buffer.format(small),
            Err(_) => buffer.format(self.mantissa),
        };
        let scale = usize::from(self.scale);
        match digits.len().checked_sub(scale) {
            Some(0) | None => {
                text.push_str("0.")?;
                text.push_str(ZEROS.get(..scale - digits.len()).ok_or(fmt::Error)?)?;
                text.push_str(digits)
            }
            Some(integer) => {
                let (whole, fraction) = digits.split_at(integer);
                text.push_str(whole)?;
                text.push(b'.')?;
                text.push_str(fraction)
            }
        }
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = Plain::new();
        self.push_to(&mut text)?;
        f.pad_integral(true, "", text.as_str()?)
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

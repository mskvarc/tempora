use crate::{
    iso::Duration,
    text::{Canonical, CanonicalForm, Text},
    unit::{TimeScale, Unit},
};
use core::fmt;

impl Duration {
    #[inline]
    pub(super) fn write_components<const N: usize>(&self, text: &mut Text<N>) -> fmt::Result {
        let mut present = Unit::ALL
            .into_iter()
            .fold(0_u8, |mask, unit| mask | (u8::from(!self.get(unit).is_zero()) << unit.index()));
        if present == 0 {
            return text.push_str("PT0S");
        }
        text.push(b'P')?;
        let mut time = false;
        while present != 0 {
            let unit = *Unit::ALL.get(present.trailing_zeros() as usize).ok_or(fmt::Error)?;
            present &= present - 1;
            if unit.time_scale() == TimeScale::Clock && !time {
                text.push(b'T')?;
                time = true;
            }
            self.get(unit).push_to(text)?;
            text.push_char(unit.designator())?;
        }
        Ok(())
    }
}

impl CanonicalForm for Duration {
    #[inline]
    fn write_canonical(&self, text: &mut Canonical) -> fmt::Result {
        self.write_components(text)
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_canonical(f)
    }
}

impl fmt::Debug for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Duration").field(&format_args!("{self}")).finish()
    }
}

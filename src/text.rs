use crate::unit::Unit;
use core::{
    fmt::{self, Alignment, Write as _},
    str,
};

const BLOCK: usize = 16;

const NUMBER: usize = 40;

const fn duration_capacity(elements: usize) -> usize {
    (3 + elements * (NUMBER + 1)).next_multiple_of(BLOCK)
}

pub(crate) type Plain = Text<{ NUMBER.next_multiple_of(BLOCK) }>;

pub(crate) type Canonical = Text<{ duration_capacity(Unit::ALL.len() - 1) }>;

pub(crate) type Components = Text<{ duration_capacity(Unit::ALL.len()) }>;

pub(crate) trait CanonicalForm {
    fn write_canonical(&self, text: &mut Canonical) -> fmt::Result;

    fn fmt_canonical(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = Canonical::new();
        self.write_canonical(&mut text)?;
        text.write_to(f)
    }
}

#[repr(align(16))]
struct Aligned<const N: usize>([u8; N]);

pub(crate) struct Text<const N: usize> {
    bytes: Aligned<N>,
    len: usize,
}

impl<const N: usize> Text<N> {
    pub(crate) const fn new() -> Text<N> {
        const { assert!(N.is_multiple_of(BLOCK), "a capacity is a whole number of blocks") };
        const { assert!(align_of::<Aligned<N>>() == BLOCK, "a text is aligned to a block") };
        Text {
            bytes: Aligned([0; N]),
            len: 0,
        }
    }

    pub(crate) fn push(&mut self, byte: u8) -> fmt::Result {
        let slot = self.bytes.0.get_mut(self.len).ok_or(fmt::Error)?;
        *slot = byte;
        self.len += 1;
        Ok(())
    }

    pub(crate) fn push_char(&mut self, character: char) -> fmt::Result {
        self.push(u8::try_from(character).ok().filter(u8::is_ascii).ok_or(fmt::Error)?)
    }

    pub(crate) fn push_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len + text.len();
        self.bytes.0.get_mut(self.len..end).ok_or(fmt::Error)?.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }

    #[inline]
    pub(crate) fn push_integer(&mut self, value: u128) -> fmt::Result {
        let mut value = match value {
            0..=9_999 => u64::try_from(value).map_err(|_| fmt::Error)?,
            _ => return self.push_str(itoa::Buffer::new().format(value)),
        };
        let count = match value {
            0..=9 => 1,
            10..=99 => 2,
            100..=999 => 3,
            _ => 4,
        };
        let end = self.len + count;
        for slot in self.bytes.0.get_mut(self.len..end).ok_or(fmt::Error)?.iter_mut().rev() {
            *slot = b'0' + u8::try_from(value % 10).map_err(|_| fmt::Error)?;
            value /= 10;
        }
        self.len = end;
        Ok(())
    }

    pub(crate) fn as_str(&self) -> Result<&str, fmt::Error> {
        let blocks = self.bytes.0.get(..self.len.next_multiple_of(BLOCK)).ok_or(fmt::Error)?;
        let text = str::from_utf8(blocks).map_err(|_| fmt::Error)?;
        text.get(..self.len).ok_or(fmt::Error)
    }

    pub(crate) fn write_to(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `Formatter::pad` would also cut the text to a precision, and `PT1H30M` cut to `PT1H` is another duration.
        let text = self.as_str()?;
        let Some(width) = f.width() else {
            return f.write_str(text);
        };
        let padding = width.saturating_sub(text.len());
        let before = match f.align() {
            None | Some(Alignment::Left) => 0,
            Some(Alignment::Center) => padding / 2,
            Some(Alignment::Right) => padding,
        };
        let fill = f.fill();
        for _ in 0..before {
            f.write_char(fill)?;
        }
        f.write_str(text)?;
        for _ in before..padding {
            f.write_char(fill)?;
        }
        Ok(())
    }
}

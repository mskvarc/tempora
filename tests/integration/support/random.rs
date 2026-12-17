use tempora::Sign;

pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next_u64() % u64::try_from(n).unwrap()).unwrap()
    }

    pub(crate) fn sign(&mut self) -> Sign {
        if self.below(2) == 0 { Sign::Positive } else { Sign::Negative }
    }
}

pub(crate) fn random_text(rng: &mut Rng) -> String {
    const GRAMMAR: &[char] = &['0', '1', '9', '.', ',', 'P', 'T', 'Y', 'M', 'W', 'D', 'H', 'S', '-', '+', ' '];
    (0..rng.below(21))
        .map(|_| {
            if rng.below(10) < 7 {
                GRAMMAR[rng.below(GRAMMAR.len())]
            } else {
                char::from_u32(u32::try_from(rng.below(0x11_0000)).unwrap()).unwrap_or('\u{fffd}')
            }
        })
        .collect()
}

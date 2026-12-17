use crate::{
    decimal::{self, Decimal, DecimalOutOfRange},
    lexical::{
        Digits,
        Lexical,
        Number,
        error::{Expected, Failure, SyntaxError, Token},
        rules::{Profiled, UnitSet},
    },
    sign::Sign,
    unit::{TimeScale, Unit},
};

#[derive(Clone, Copy)]
enum PartEnd {
    Empty,
    Open,
    Closed,
}

#[derive(Clone, Copy)]
pub(crate) struct NumberRead<'a> {
    number: Number<'a>,
    integer: Digits<'a>,
    fraction: Option<Digits<'a>>,
}

impl NumberRead<'_> {
    #[inline]
    pub(crate) fn to_decimal(self) -> Result<Decimal, DecimalOutOfRange> {
        Decimal::from_digits(self.integer.0.as_bytes(), self.fraction.map(|Digits(digits)| digits.as_bytes()))
    }
}

pub(crate) trait Elements<'a> {
    fn take(&mut self, unit: Unit, number: NumberRead<'a>);
}

impl<'a, V> Elements<'a> for Lexical<'a, V> {
    fn take(&mut self, unit: Unit, number: NumberRead<'a>) {
        self.numbers[unit.index()] = Some(number.number);
    }
}

pub(crate) fn read<V: Profiled>(text: &str) -> Result<Lexical<'_, V>, SyntaxError> {
    let mut lexical = Lexical::new(text);
    lexical.sign = read_into::<V>(text, &mut lexical)?;
    Ok(lexical)
}

pub(crate) fn read_into<'a, V: Profiled>(text: &'a str, elements: &mut impl Elements<'a>) -> Result<Sign, SyntaxError> {
    let mut input = text;
    duration::<V>(&mut input, elements).map_err(|failure| failure.locate(V::PROFILE, text))
}

fn duration<'a, V: Profiled>(input: &mut &'a str, elements: &mut impl Elements<'a>) -> Result<Sign, Failure> {
    let sign = if V::RULES.minus && eat(input, b'-') { Sign::Negative } else { Sign::Positive };
    if !eat(input, b'P') {
        let start = match sign {
            Sign::Positive if V::RULES.minus => const { Expected::of(Token::MinusSign).with(Token::DurationDesignator) },
            Sign::Positive | Sign::Negative => const { Expected::of(Token::DurationDesignator) },
        };
        return Err(Failure::at(input, start));
    }

    let clock = const { V::RULES.units.of_scale(TimeScale::Clock) };
    let mut allowed = const { V::RULES.units.of_scale(TimeScale::Calendar) };
    let mut end = PartEnd::Empty;
    let mut time = false;
    loop {
        if starts_number::<V>(allowed, input) {
            let (unit, closed) = element::<V>(allowed, input, elements)?;
            if closed {
                end = PartEnd::Closed;
                break;
            }
            allowed = allowed.after(unit).without(Unit::Weeks);
            end = PartEnd::Open;
        } else if !time && !clock.is_empty() && eat(input, b'T') {
            time = true;
            allowed = clock;
            end = PartEnd::Empty;
        } else {
            break;
        }
    }
    match end {
        PartEnd::Open | PartEnd::Closed if input.is_empty() => Ok(sign),
        PartEnd::Empty | PartEnd::Open | PartEnd::Closed => Err(Failure::at(input, following::<V>(end, allowed, !time && !clock.is_empty()))),
    }
}

const fn following<V: Profiled>(end: PartEnd, allowed: UnitSet, time_may_start: bool) -> Expected {
    match end {
        PartEnd::Closed => Expected::of(Token::End),
        PartEnd::Empty | PartEnd::Open => {
            let mut expected = number_start_tokens::<V>(allowed);
            if time_may_start {
                expected = expected.with(Token::TimeDesignator);
            }
            if matches!(end, PartEnd::Open) {
                expected = expected.with(Token::End);
            }
            expected
        }
    }
}

const fn decimal_sign_may_start_number<V: Profiled>(allowed: UnitSet) -> bool {
    V::RULES.empty_digits && !allowed.intersection(V::RULES.fractions).is_empty()
}

const fn number_start_tokens<V: Profiled>(allowed: UnitSet) -> Expected {
    if allowed.is_empty() {
        Expected::NONE
    } else if decimal_sign_may_start_number::<V>(allowed) {
        Expected::of(Token::Digit).union(const { V::RULES.decimal_sign_tokens() })
    } else {
        Expected::of(Token::Digit)
    }
}

fn starts_number<V: Profiled>(allowed: UnitSet, input: &str) -> bool {
    match input.as_bytes().first() {
        Some(byte) if byte.is_ascii_digit() => !allowed.is_empty(),
        Some(&byte) => decimal_sign_may_start_number::<V>(allowed) && V::RULES.decimal_sign(char::from(byte)).is_some(),
        None => false,
    }
}

fn element<'a, V: Profiled>(allowed: UnitSet, input: &mut &'a str, elements: &mut impl Elements<'a>) -> Result<(Unit, bool), Failure> {
    let fractions = allowed.intersection(V::RULES.fractions);
    let start = *input;
    let integer = Digits(digits(input));
    let decimal_sign = !fractions.is_empty() && eat_map(input, |byte| V::RULES.decimal_sign(char::from(byte))).is_some();
    let fraction = if decimal_sign {
        let fraction = Digits(digits(input));
        if fraction.is_empty() && (integer.is_empty() || !V::RULES.empty_digits) {
            return Err(Failure::at(input, Expected::of(Token::Digit)));
        }
        Some(fraction)
    } else {
        None
    };
    let number = Number(start.split_at(start.len() - input.len()).0);
    let designators = if fraction.is_some() { fractions } else { allowed };
    let Some(unit) = eat_map(input, |byte| designators.designated(char::from(byte))) else {
        let expected = Expected::of(Token::Digit).union(Expected::designators(designators));
        let expected = if decimal_sign || fractions.is_empty() {
            expected
        } else {
            expected.union(const { V::RULES.decimal_sign_tokens() })
        };
        return Err(Failure::at(input, expected));
    };
    elements.take(unit, NumberRead { number, integer, fraction });
    Ok((unit, unit == Unit::Weeks || fraction.is_some()))
}

fn digits<'a>(input: &mut &'a str) -> &'a str {
    let text = *input;
    let (run, rest) = text.split_at(decimal::leading_digits(text.as_bytes()));
    *input = rest;
    run
}

fn eat(input: &mut &str, character: u8) -> bool {
    eat_map(input, |byte| (byte == character).then_some(())).is_some()
}

fn eat_map<T>(input: &mut &str, map: impl Fn(u8) -> Option<T>) -> Option<T> {
    let text = *input;
    let value = text.as_bytes().first().filter(|byte| byte.is_ascii()).and_then(|&byte| map(byte))?;
    *input = text.split_at(1).1;
    Some(value)
}

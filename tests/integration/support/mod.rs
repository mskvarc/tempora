pub(crate) mod random;

use crate::support::random::Rng;
use core::{
    fmt::{Debug, Display},
    hash::{Hash, Hasher},
    str::FromStr,
};
use pretty_assertions::assert_eq;
use regex::Regex;
use std::hash::DefaultHasher;
use tempora::{
    Decimal,
    Sign,
    TimeScale,
    Unit,
    lexical::{DecimalSign, Lexical, SyntaxError, Token},
};

pub(crate) fn decimal(mantissa: u128, scale: u8) -> Decimal {
    Decimal::new(mantissa, scale).unwrap()
}

pub(crate) fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

pub(crate) fn assert_fixed_point<V>(text: &str, value: &V)
where
    V: FromStr<Err: Display> + Display + PartialEq + Debug,
{
    let written = value.to_string();
    let again: V = written
        .parse()
        .unwrap_or_else(|error| panic!("{text} writes {written}, which does not read: {error}"));
    assert_eq!(&again, value, "{text} writes {written}");
    assert_eq!(again.to_string(), written, "{text} writes {written}");
}

pub(crate) type Written<'a> = (Unit, &'a str, Option<(DecimalSign, &'a str)>);

pub(crate) fn written<'a, V>(lexical: &Lexical<'a, V>) -> (Sign, Vec<Written<'a>>) {
    let elements = lexical
        .elements()
        .map(|element| {
            let number = element.number();
            (
                element.unit(),
                number.integer().as_str(),
                number.fraction().map(|(sign, digits)| (sign, digits.as_str())),
            )
        })
        .collect();
    (lexical.sign(), elements)
}

pub(crate) fn assert_rebuilt<V>(text: &str, lexical: &Lexical<'_, V>) {
    let mut rebuilt = String::from(match lexical.sign() {
        Sign::Positive => "P",
        Sign::Negative => "-P",
    });
    let mut time = false;
    for element in lexical.elements() {
        if element.unit().time_scale() == TimeScale::Clock && !time {
            rebuilt.push('T');
            time = true;
        }
        let number = element.number();
        let fraction = number.fraction().map(|(sign, digits)| {
            let sign = match sign {
                DecimalSign::Comma => ',',
                DecimalSign::FullStop => '.',
            };
            format!("{sign}{}", digits.as_str())
        });
        assert_eq!(
            format!("{}{}", number.integer().as_str(), fraction.unwrap_or_default()),
            number.as_str(),
            "{text}"
        );
        rebuilt.push_str(number.as_str());
        rebuilt.push(element.unit().designator());
    }
    assert_eq!(rebuilt, text);
}

const ALPHABET: &str = "0123456789-+.,PpYMWDTHS é";

fn concatenations(fragments: &[&str], exhaustive: usize, random: usize, max: usize) -> Vec<String> {
    let mut result = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..exhaustive {
        layer = layer
            .iter()
            .flat_map(|prefix| fragments.iter().map(move |fragment| format!("{prefix}{fragment}")))
            .collect();
        result.extend(layer.iter().cloned());
    }
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..random {
        let len = 1 + rng.below(max);
        result.push((0..len).map(|_| fragments[rng.below(fragments.len())]).collect());
    }
    result
}

pub(crate) fn fragments() -> Vec<String> {
    concatenations(&["P", "T", "0", "1", "5", ".", ",", "Y", "M", "W", "D", "H", "S", "-", "é", " "], 4, 50_000, 10)
}

fn product(slots: &[&[&str]]) -> Vec<String> {
    slots.iter().fold(vec![String::new()], |prefixes, candidates| {
        prefixes
            .iter()
            .flat_map(|prefix| candidates.iter().map(move |candidate| format!("{prefix}{candidate}")))
            .collect()
    })
}

fn mutations(seeds: &[String], count: usize) -> Vec<String> {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    (0..count)
        .map(|_| {
            let mut chars: Vec<char> = seeds[rng.below(seeds.len())].chars().collect();
            let index = rng.below(chars.len() + 1);
            let character = alphabet[rng.below(alphabet.len())];
            match rng.below(4) {
                0 if index < chars.len() => {
                    chars.remove(index);
                }
                1 if index + 1 < chars.len() => chars.swap(index, index + 1),
                2 if index < chars.len() => chars[index] = character,
                _ => chars.insert(index, character),
            }
            chars.into_iter().collect()
        })
        .collect()
}

pub(crate) fn structured(slots: &[&[&str]], accepts: impl Fn(&str) -> bool) -> Vec<String> {
    let mut inputs = product(slots);
    let seeds: Vec<String> = inputs.iter().filter(|text| accepts(text)).cloned().collect();
    inputs.extend(mutations(&seeds, 50_000));
    inputs
}

pub(crate) fn assert_language(accepts: impl Fn(&str) -> bool, patterns: &[&str], inputs: &[String]) {
    let expressions: Vec<Regex> = patterns.iter().map(|pattern| Regex::new(&format!(r"\A(?:{pattern})\z")).unwrap()).collect();
    let wrong: Vec<&String> = inputs
        .iter()
        .filter(|text| accepts(text) != expressions.iter().all(|expression| expression.is_match(text)))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} inputs disagree with {patterns:?}, e.g. {:?}",
        wrong.len(),
        inputs.len(),
        &wrong[..wrong.len().min(10)]
    );
    let accepted = inputs.iter().filter(|text| accepts(text)).count();
    assert!(
        accepted > 0 && accepted < inputs.len(),
        "inputs for {patterns:?} are all accepted or all refused"
    );
}

const CONTINUATIONS: [(char, &[Token]); 12] = [
    ('-', &[Token::MinusSign]),
    ('P', &[Token::DurationDesignator]),
    ('0', &[Token::Digit]),
    (',', &[Token::DecimalSign(DecimalSign::Comma)]),
    ('.', &[Token::DecimalSign(DecimalSign::FullStop)]),
    ('Y', &[Token::Designator(Unit::Years)]),
    ('M', &[Token::Designator(Unit::Months), Token::Designator(Unit::Minutes)]),
    ('W', &[Token::Designator(Unit::Weeks)]),
    ('D', &[Token::Designator(Unit::Days)]),
    ('H', &[Token::Designator(Unit::Hours)]),
    ('S', &[Token::Designator(Unit::Seconds)]),
    ('T', &[Token::TimeDesignator]),
];

pub(crate) fn assert_position(text: &str, parse: impl Fn(&str) -> Result<(), SyntaxError>) {
    let Err(error) = parse(text) else { return };
    let position = error.position();
    assert!(text.is_char_boundary(position), "{text:?} fails inside a character at {position}");
    if let Err(prefix) = parse(&text[..position]) {
        assert_eq!(prefix.position(), position, "{text:?} fails at {position}, but its beginning fails earlier");
    }
    if let Some(character) = text[position..].chars().next() {
        let through = &text[..position + character.len_utf8()];
        let at = parse(through).map_err(|error| error.position());
        assert_eq!(at, Err(position), "{text:?} fails at {position}, but {through:?} does not fail there");
    }
    let before = &text[..position];
    let expected = error.expected();
    for (character, tokens) in CONTINUATIONS {
        let candidate = format!("{before}{character}");
        let reads_past = parse(&candidate).map_or_else(|error| error.position() > position, |()| true);
        let listed = tokens.iter().any(|&token| expected.contains(token));
        assert_eq!(
            listed, reads_past,
            "{text:?} at {position}: {character:?} continues {before:?}, but `{expected}` disagrees"
        );
    }
    let ends = parse(before).is_ok();
    assert_eq!(
        expected.contains(Token::End),
        ends,
        "{text:?} at {position}: {before:?} ends a duration, but `{expected}` disagrees"
    );
}

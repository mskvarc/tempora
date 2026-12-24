use crate::{
    lexical::{DecimalSign, Profile, rules::UnitSet},
    unit::Unit,
};
use core::{error::Error, fmt};

/// A kind of character, or the end of the text, that a duration may continue with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Token {
    /// The minus sign `-` before the duration designator.
    MinusSign,
    /// The duration designator `P`.
    DurationDesignator,
    /// An ASCII digit.
    Digit,
    /// A decimal sign the profile allows.
    DecimalSign(DecimalSign),
    /// The designator of a unit the profile allows there.
    Designator(Unit),
    /// The time designator `T`.
    TimeDesignator,
    /// The end of the text.
    End,
}

impl Token {
    const ALL: [Token; 14] = [
        Token::MinusSign,
        Token::DurationDesignator,
        Token::Digit,
        Token::DecimalSign(DecimalSign::Comma),
        Token::DecimalSign(DecimalSign::FullStop),
        Token::Designator(Unit::Years),
        Token::Designator(Unit::Months),
        Token::Designator(Unit::Weeks),
        Token::Designator(Unit::Days),
        Token::Designator(Unit::Hours),
        Token::Designator(Unit::Minutes),
        Token::Designator(Unit::Seconds),
        Token::TimeDesignator,
        Token::End,
    ];

    const fn bit(self) -> u16 {
        let position = match self {
            Token::MinusSign => 0,
            Token::DurationDesignator => 1,
            Token::Digit => 2,
            Token::DecimalSign(DecimalSign::Comma) => 3,
            Token::DecimalSign(DecimalSign::FullStop) => 4,
            Token::Designator(unit) => 5 + unit.index(),
            Token::TimeDesignator => 12,
            Token::End => 13,
        };
        1 << position
    }
}

const _: () = {
    let mut position = 0;
    while position < Token::ALL.len() {
        assert!(Token::ALL[position].bit() == 1 << position, "a token's bit is its position in Token::ALL");
        position += 1;
    }
};

const DESIGNATORS: Expected = Expected::designators(UnitSet::ALL);

/// The tokens a duration of a profile may continue with where reading stopped. `Display` lists them as a syntax error's
/// message does.
///
/// ```
/// use tempora::{
///     Unit,
///     iso,
///     lexical::{DecimalSign, Token},
/// };
///
/// let expected = iso::Duration::parse_lexical("P1Y1W")
///     .unwrap_err()
///     .expected();
/// assert!(expected.contains(Token::DecimalSign(DecimalSign::Comma)));
/// assert!(!expected.contains(Token::Designator(Unit::Weeks)));
/// assert_eq!(
///     expected.to_string(),
///     "a digit, a comma, a full stop or a designator (M or D)"
/// );
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Expected(u16);

impl Expected {
    /// Whether a duration continues with `token`.
    #[must_use]
    pub const fn contains(self, token: Token) -> bool {
        self.0 & token.bit() != 0
    }

    /// The tokens, in the order of [`Token`]'s variants and the units' written order.
    pub fn tokens(self) -> impl Iterator<Item = Token> {
        Token::ALL.into_iter().filter(move |&token| self.contains(token))
    }

    pub(super) const NONE: Expected = Expected(0);

    pub(super) const fn of(token: Token) -> Expected {
        Expected(token.bit())
    }

    pub(super) const fn with(self, token: Token) -> Expected {
        Expected(self.0 | token.bit())
    }

    pub(super) const fn union(self, other: Expected) -> Expected {
        Expected(self.0 | other.0)
    }

    pub(super) const fn designators(units: UnitSet) -> Expected {
        let mut expected = Expected::NONE;
        let mut index = 0;
        while index < Unit::ALL.len() {
            let unit = Unit::ALL[index];
            if units.contains(unit) {
                expected = expected.with(Token::Designator(unit));
            }
            index += 1;
        }
        expected
    }
}

impl fmt::Debug for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.tokens()).finish()
    }
}

#[derive(Clone, Copy)]
enum Phrase {
    Words(&'static str),
    Designators(Expected),
}

impl Expected {
    fn phrases(self) -> impl Iterator<Item = Phrase> {
        let designators = Expected(self.0 & DESIGNATORS.0);
        self.tokens().filter_map(move |token| match token {
            Token::MinusSign => Some(Phrase::Words("a minus sign")),
            Token::DurationDesignator => Some(Phrase::Words("the duration designator P")),
            Token::Digit => Some(Phrase::Words("a digit")),
            Token::DecimalSign(DecimalSign::Comma) => Some(Phrase::Words("a comma")),
            Token::DecimalSign(DecimalSign::FullStop) => Some(Phrase::Words("a full stop")),
            Token::Designator(_) => (designators.tokens().next() == Some(token)).then_some(Phrase::Designators(designators)),
            Token::TimeDesignator => Some(Phrase::Words("the time designator T")),
            Token::End => Some(Phrase::Words("the end of the duration")),
        })
    }

    fn units(self) -> impl Iterator<Item = Unit> {
        Unit::ALL.into_iter().filter(move |&unit| self.contains(Token::Designator(unit)))
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.phrases().count();
        if count == 0 {
            return f.write_str("nothing");
        }
        for (index, phrase) in self.phrases().enumerate() {
            write_separator(f, index, count)?;
            match phrase {
                Phrase::Words(words) => f.write_str(words)?,
                Phrase::Designators(designators) => {
                    let units = designators.units().count();
                    f.write_str(if units == 1 { "the designator " } else { "a designator (" })?;
                    for (position, unit) in designators.units().enumerate() {
                        write_separator(f, position, units)?;
                        fmt::Write::write_char(f, unit.designator())?;
                    }
                    if units != 1 {
                        f.write_str(")")?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn write_separator(f: &mut fmt::Formatter<'_>, index: usize, count: usize) -> fmt::Result {
    match index {
        0 => Ok(()),
        _ if index + 1 == count => f.write_str(" or "),
        _ => f.write_str(", "),
    }
}

/// A text that is not a duration of the profile it was read with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SyntaxError {
    profile: Profile,
    position: usize,
    expected: Expected,
}

impl SyntaxError {
    /// The profile the text was read with.
    #[must_use]
    pub const fn profile(&self) -> Profile {
        self.profile
    }

    /// The byte offset of the first character no duration of the profile continues with, or the text's length when the
    /// text ends early.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.position
    }

    /// The tokens a duration of the profile may continue with at [`SyntaxError::position`].
    #[must_use]
    pub const fn expected(&self) -> Expected {
        self.expected
    }
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let SyntaxError { profile, position, expected } = self;
        write!(f, "not an {profile}: expected {expected} at position {position}")
    }
}

impl Error for SyntaxError {}

pub(super) struct Failure {
    remaining: usize,
    expected: Expected,
}

impl Failure {
    pub(super) const fn at(input: &str, expected: Expected) -> Failure {
        Failure {
            remaining: input.len(),
            expected,
        }
    }

    pub(super) const fn locate(self, profile: Profile, text: &str) -> SyntaxError {
        SyntaxError {
            profile,
            position: text.len() - self.remaining,
            expected: self.expected,
        }
    }
}

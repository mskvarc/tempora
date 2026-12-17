/// The sign of an XSD duration. ISO 8601 durations have none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Sign {
    /// No sign. The duration is positive or zero.
    #[default]
    Positive,
    /// A minus sign `-`.
    Negative,
}

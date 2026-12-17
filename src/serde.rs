use crate::{
    decimal::Decimal,
    iso,
    lexical::rules::Profiled,
    text::{Canonical, CanonicalForm, Plain},
    xsd,
};
use core::{fmt, marker::PhantomData, str::FromStr};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{self, Visitor},
    ser::Error as _,
};

struct TextVisitor<T> {
    expecting: fn(&mut fmt::Formatter<'_>) -> fmt::Result,
    value: PhantomData<fn() -> T>,
}

impl<T> Visitor<'_> for TextVisitor<T>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (self.expecting)(f)
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<T, E> {
        text.parse().map_err(E::custom)
    }
}

fn serialize_canonical<S: Serializer>(value: &impl CanonicalForm, serializer: S) -> Result<S::Ok, S::Error> {
    let mut text = Canonical::new();
    value.write_canonical(&mut text).map_err(S::Error::custom)?;
    serializer.serialize_str(text.as_str().map_err(S::Error::custom)?)
}

fn deserialize_lexical<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: Profiled + FromStr,
    T::Err: fmt::Display,
    D: Deserializer<'de>,
{
    deserializer.deserialize_str(TextVisitor {
        expecting: |f| write!(f, "an {}", T::PROFILE),
        value: PhantomData,
    })
}

macro_rules! duration_serde {
    ($($value:ty),*) => {
        $(
            impl Serialize for $value {
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serialize_canonical(self, serializer)
                }
            }

            impl<'de> Deserialize<'de> for $value {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$value, D::Error> {
                    deserialize_lexical(deserializer)
                }
            }
        )*
    };
}

duration_serde!(iso::Duration, xsd::Duration, xsd::DayTimeDuration, xsd::YearMonthDuration);

impl Serialize for Decimal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut text = Plain::new();
        self.push_to(&mut text).map_err(S::Error::custom)?;
        serializer.serialize_str(text.as_str().map_err(S::Error::custom)?)
    }
}

impl<'de> Deserialize<'de> for Decimal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Decimal, D::Error> {
        deserializer.deserialize_str(TextVisitor {
            expecting: |f| f.write_str("a decimal in plain notation"),
            value: PhantomData,
        })
    }
}

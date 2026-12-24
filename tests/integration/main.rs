//! Integration tests of the public API.

mod decimal;
mod errors;
mod iso_lexical;
mod iso_oracle;
mod iso_values;
#[cfg(feature = "serde")]
mod serde;
mod support;
mod utc_without_leap_seconds;
mod xsd_lexical;
mod xsd_oracle;
mod xsd_values;

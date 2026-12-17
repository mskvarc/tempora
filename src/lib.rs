#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![no_std]

mod decimal;
pub mod iso;
pub mod lexical;
#[cfg(feature = "serde")]
mod serde;
mod sign;
mod text;
mod unit;
pub mod utc_without_leap_seconds;
pub mod xsd;

pub use decimal::{Decimal, DecimalOutOfRange, ParseDecimalError};
pub use sign::Sign;
pub use unit::{TimeScale, Unit};

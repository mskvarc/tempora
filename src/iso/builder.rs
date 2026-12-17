use crate::{
    decimal::Decimal,
    iso::{Duration, error::BuildError},
    text::Components,
    unit::Unit,
};
use core::fmt;

/// Collects the components of an ISO 8601 duration. [`Builder::build`] checks the invariants.
///
/// [`Duration::builder`] and `Builder::default()` start with every component zero. [`Builder::from`] starts with the
/// components of a duration.
///
/// ```
/// use tempora::{
///     Decimal,
///     Unit,
///     iso::{Builder, Duration},
/// };
///
/// let duration = Duration::builder()
///     .hours(Decimal::from_integer(1))
///     .minutes(Decimal::from_integer(30))
///     .build()?;
/// assert_eq!(duration.to_string(), "PT1H30M");
///
/// let changed = Builder::from(duration)
///     .set(Unit::Minutes, Decimal::from_integer(45))
///     .build()?;
/// assert_eq!(changed.to_string(), "PT1H45M");
/// # Ok::<(), tempora::iso::BuildError>(())
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Builder {
    components: [Decimal; Unit::ALL.len()],
}

macro_rules! setters {
    ($($name:ident => $unit:ident;)*) => {
        impl Builder {
            $(
                #[doc = concat!("Sets the ", stringify!($name), " component. Zero leaves the unit absent.")]
                #[must_use]
                pub const fn $name(self, value: Decimal) -> Builder {
                    self.set(Unit::$unit, value)
                }
            )*
        }
    };
}

setters! {
    years => Years;
    months => Months;
    weeks => Weeks;
    days => Days;
    hours => Hours;
    minutes => Minutes;
    seconds => Seconds;
}

impl Builder {
    /// Sets the component of `unit`. Zero leaves the unit absent.
    #[must_use]
    pub const fn set(mut self, unit: Unit, value: Decimal) -> Builder {
        self.components[unit.index()] = value;
        self
    }

    /// Builds the duration.
    ///
    /// # Errors
    ///
    /// [`BuildError::WeeksCombined`] when weeks sit beside another non-zero component, and
    /// [`BuildError::FractionBeforeLowest`] when a component other than the lowest non-zero one has a fraction.
    pub const fn build(self) -> Result<Duration, BuildError> {
        let components = self.components;
        let mut lowest = None;
        let mut beside_weeks = false;
        let mut index = 0;
        while index < components.len() {
            if !components[index].is_zero() {
                lowest = Some(index);
                beside_weeks |= index != Unit::Weeks.index();
            }
            index += 1;
        }
        if beside_weeks && !components[Unit::Weeks.index()].is_zero() {
            return Err(BuildError::WeeksCombined);
        }
        let mut index = 0;
        while index < components.len() {
            if !components[index].is_integer() && !matches!(lowest, Some(lowest) if lowest == index) {
                return Err(BuildError::FractionBeforeLowest { unit: Unit::ALL[index] });
            }
            index += 1;
        }
        Ok(Duration { components })
    }
}

impl Duration {
    /// A builder with every component zero.
    #[must_use]
    pub const fn builder() -> Builder {
        Builder {
            components: Duration::ZERO.components,
        }
    }
}

impl From<Duration> for Builder {
    fn from(duration: Duration) -> Builder {
        Builder {
            components: duration.components,
        }
    }
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = Components::new();
        Duration { components: self.components }.write_components(&mut text)?;
        f.debug_tuple("Builder").field(&format_args!("{}", text.as_str()?)).finish()
    }
}

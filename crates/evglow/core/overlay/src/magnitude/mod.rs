mod error;

pub use error::MagnitudeError;

use crate::decimal::Decimal;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Magnitude {
    decimal: Decimal,
}

impl Layer for Magnitude {
    type Layer = DomainLayer;
}

impl ValueObject for Magnitude {}

impl Magnitude {
    pub const UNIT: f64 = 1.0;

    pub fn decimal(&self) -> Decimal {
        self.decimal
    }
}

impl TryFrom<Decimal> for Magnitude {
    type Error = MagnitudeError;

    fn try_from(decimal: Decimal) -> Result<Self, Self::Error> {
        if decimal.value() > 0.0 {
            return Ok(Self { decimal });
        }
        Err(MagnitudeError::Sign { decimal })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_positive_decimal_is_a_magnitude() {
        let decimal = Decimal::try_from(Magnitude::UNIT).unwrap();

        let magnitude = Magnitude::try_from(decimal).unwrap();

        assert_eq!(magnitude.decimal(), decimal);
    }

    #[test]
    fn a_decimal_that_is_not_positive_is_an_error() {
        let decimal = Decimal::default();

        let outcome = Magnitude::try_from(decimal);

        assert_eq!(outcome, Err(MagnitudeError::Sign { decimal }));
    }
}

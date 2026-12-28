use crate::decimal::Decimal;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum MagnitudeError {
    Sign { decimal: Decimal },
}

impl Layer for MagnitudeError {
    type Layer = DomainLayer;
}

impl fmt::Display for MagnitudeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sign { decimal } => write!(formatter, "{decimal} is not greater than zero"),
        }
    }
}

impl core::error::Error for MagnitudeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_sign_is_an_error_that_states_the_decimal() {
        let decimal = Decimal::try_from(-3.0).unwrap();

        let text = MagnitudeError::Sign { decimal }.to_string();

        assert_eq!(text, "-3 is not greater than zero");
    }
}

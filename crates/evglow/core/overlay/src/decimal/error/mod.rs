use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum DecimalError {
    Infinity,
}

impl Layer for DecimalError {
    type Layer = DomainLayer;
}

impl fmt::Display for DecimalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Infinity => write!(formatter, "the value is not finite"),
        }
    }
}

impl core::error::Error for DecimalError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_infinite_value_is_an_error_that_states_it() {
        let error = DecimalError::Infinity;

        let text = error.to_string();

        assert_eq!(text, "the value is not finite");
    }
}

mod error;

pub use error::DecimalError;

use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, Copy, Default)]
pub struct Decimal {
    value: f64,
}

impl Layer for Decimal {
    type Layer = DomainLayer;
}

impl ValueObject for Decimal {}

impl Decimal {
    pub fn value(&self) -> f64 {
        self.value
    }
}

impl TryFrom<f64> for Decimal {
    type Error = DecimalError;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if value.is_finite() {
            return Ok(Self { value });
        }
        Err(DecimalError::Infinity)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, decimal: &Self) -> bool {
        self.cmp(decimal) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, decimal: &Self) -> Option<Ordering> {
        Some(self.cmp(decimal))
    }
}

impl Ord for Decimal {
    fn cmp(&self, decimal: &Self) -> Ordering {
        self.value.total_cmp(&decimal.value)
    }
}

impl Hash for Decimal {
    fn hash<HasherType: Hasher>(&self, hasher: &mut HasherType) {
        self.value.to_bits().hash(hasher);
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use alloc::string::ToString;
    use std::collections::HashSet;

    #[test]
    fn a_finite_value_is_a_decimal() {
        let value = 1860.5;

        let decimal = Decimal::try_from(value).unwrap();

        assert_eq!(decimal.value(), value);
        assert_eq!(decimal.to_string(), "1860.5");
    }

    #[test]
    fn a_value_without_an_end_is_an_error() {
        let values = [f64::INFINITY, f64::NEG_INFINITY, f64::NAN];

        let outcomes = values.map(Decimal::try_from);

        assert_eq!(outcomes, [Err(DecimalError::Infinity); 3]);
    }

    #[test]
    fn decimals_are_ordered_and_hashed_by_their_value() {
        let decimal = Decimal::try_from(-2.5).unwrap();
        let next_decimal = Decimal::default();

        let decimals = HashSet::from([decimal, next_decimal, next_decimal]);

        assert!(decimal < next_decimal);
        assert_eq!(decimals.len(), 2);
    }
}

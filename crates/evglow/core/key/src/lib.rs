pub mod motion;
pub mod set;
pub mod stroke;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    name: String,
}

impl Layer for Key {
    type Layer = DomainLayer;
}

impl ValueObject for Key {}

impl Key {
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl From<String> for Key {
    fn from(name: String) -> Self {
        Self { name }
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::Key;

        pub fn key_factory(name: &str) -> Key {
            Key::from(String::from(name))
        }
    }

    #[test]
    fn a_key_reads_as_its_name() {
        let name = String::from("KEY_A");

        let key = Key::from(name);

        assert_eq!(key.name(), "KEY_A");
        assert_eq!(key.to_string(), "KEY_A");
    }
}

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceName {
    text: String,
}

impl Layer for DeviceName {
    type Layer = DomainLayer;
}

impl ValueObject for DeviceName {}

impl DeviceName {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for DeviceName {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for DeviceName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_reads_as_its_text() {
        let text = String::from("Wooting 60HE");

        let device_name = DeviceName::from(text);

        assert_eq!(device_name.text(), "Wooting 60HE");
        assert_eq!(device_name.to_string(), "Wooting 60HE");
    }
}

use alloc::string::String;
use core::fmt;
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DevicePath {
    text: String,
}

impl Layer for DevicePath {
    type Layer = DomainLayer;
}

impl ValueObject for DevicePath {}

impl Identifier for DevicePath {}

impl DevicePath {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for DevicePath {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for DevicePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_path_reads_as_its_text() {
        let text = String::from("/dev/input/event3");

        let device_path = DevicePath::from(text);

        assert_eq!(device_path.text(), "/dev/input/event3");
        assert_eq!(device_path.to_string(), "/dev/input/event3");
    }
}

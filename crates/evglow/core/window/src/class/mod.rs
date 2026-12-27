use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowClass {
    text: String,
}

impl Layer for WindowClass {
    type Layer = DomainLayer;
}

impl ValueObject for WindowClass {}

impl WindowClass {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for WindowClass {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for WindowClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_reads_as_its_text() {
        let text = String::from("gamescope");

        let window_class = WindowClass::from(text);

        assert_eq!(window_class.text(), "gamescope");
        assert_eq!(window_class.to_string(), "gamescope");
    }
}

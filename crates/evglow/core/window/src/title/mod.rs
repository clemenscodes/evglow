use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowTitle {
    text: String,
}

impl Layer for WindowTitle {
    type Layer = DomainLayer;
}

impl ValueObject for WindowTitle {}

impl WindowTitle {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for WindowTitle {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for WindowTitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_reads_as_its_text() {
        let text = String::from("Counter-Strike 2");

        let window_title = WindowTitle::from(text);

        assert_eq!(window_title.text(), "Counter-Strike 2");
        assert_eq!(window_title.to_string(), "Counter-Strike 2");
    }
}

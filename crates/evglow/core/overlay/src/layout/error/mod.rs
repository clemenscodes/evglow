use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LayoutError {
    Absence { layout_name: String },
}

impl Layer for LayoutError {
    type Layer = DomainLayer;
}

impl fmt::Display for LayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absence { layout_name } => write!(
                formatter,
                "there is no layout {layout_name:?}, only qwerty and qwertz"
            ),
        }
    }
}

impl core::error::Error for LayoutError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_absent_layout_is_an_error_that_names_it() {
        let layout_name = String::from("dvorak");

        let text = LayoutError::Absence { layout_name }.to_string();

        let expectation = r#"there is no layout "dvorak", only qwerty and qwertz"#;
        assert_eq!(text, expectation);
    }
}

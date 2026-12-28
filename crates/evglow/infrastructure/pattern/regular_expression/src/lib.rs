mod error;

pub use error::PatternError;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::pattern;
use regex::Regex;

#[derive(Clone, Debug)]
pub struct Pattern {
    regex: Regex,
}

impl Layer for Pattern {
    type Layer = InfrastructureLayer;
}

impl Adapter for Pattern {}

impl Port for Pattern {}

impl DrivenPort for Pattern {}

impl pattern::Pattern for Pattern {
    fn is_match(&self, text: &str) -> bool {
        self.regex.is_match(text)
    }
}

impl TryFrom<&str> for Pattern {
    type Error = PatternError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        Regex::new(text)
            .map(|regex| Self { regex })
            .map_err(PatternError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::pattern::Pattern as _;

    #[test]
    fn a_pattern_matches_any_part_of_a_text() {
        let pattern = Pattern::try_from("Counter-Strike [12]").unwrap();
        let texts = ["Counter-Strike 2", "a Counter-Strike 1 server", "Mail"];

        let outcomes = texts.map(|text| pattern.is_match(text));

        assert_eq!(outcomes, [true, true, false]);
    }

    #[test]
    fn a_text_that_is_no_regular_expression_is_an_error() {
        let text = "(";

        let error = Pattern::try_from(text).unwrap_err();

        assert!(matches!(error, PatternError::Syntax { .. }));
        assert!(
            error
                .to_string()
                .starts_with("invalid regular expression: ")
        );
    }
}

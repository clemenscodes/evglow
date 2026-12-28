use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum PatternError {
    Syntax { error: regex::Error },
}

impl Layer for PatternError {
    type Layer = InfrastructureLayer;
}

impl From<regex::Error> for PatternError {
    fn from(error: regex::Error) -> Self {
        Self::Syntax { error }
    }
}

impl fmt::Display for PatternError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { error } => write!(formatter, "invalid regular expression: {error}"),
        }
    }
}

impl core::error::Error for PatternError {}

mod error;

pub use error::LayoutError;

use alloc::string::String;
use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Layout {
    #[default]
    Qwerty,
    Qwertz,
}

impl Layer for Layout {
    type Layer = DomainLayer;
}

impl ValueObject for Layout {}

impl FromStr for Layout {
    type Err = LayoutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "qwerty" => Ok(Self::Qwerty),
            "qwertz" => Ok(Self::Qwertz),
            _ => {
                let layout_name = String::from(text);
                Err(LayoutError::Absence { layout_name })
            }
        }
    }
}

impl fmt::Display for Layout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Qwerty => write!(formatter, "qwerty"),
            Self::Qwertz => write!(formatter, "qwertz"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_layout_is_parsed_from_its_name_and_reads_as_it() {
        let layout_names = ["qwerty", "qwertz"];

        let layouts = layout_names.map(|name| name.parse::<Layout>().unwrap());

        assert_eq!(layouts, [Layout::Qwerty, Layout::Qwertz]);
        assert_eq!(layouts.map(|layout| layout.to_string()), layout_names);
    }

    #[test]
    fn an_absent_layout_is_an_error() {
        let layout_name = String::from("dvorak");

        let outcome = layout_name.parse::<Layout>();

        assert_eq!(outcome, Err(LayoutError::Absence { layout_name }));
    }
}

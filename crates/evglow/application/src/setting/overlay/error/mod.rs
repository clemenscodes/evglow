use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_overlay::decimal::DecimalError;
use evglow_core_overlay::layout::LayoutError;
use evglow_core_overlay::magnitude::MagnitudeError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum OverlaySettingError {
    Layout { layout_name: String },
    Infinity,
    Sign { value: f64 },
}

impl Layer for OverlaySettingError {
    type Layer = ApplicationLayer;
}

impl From<LayoutError> for OverlaySettingError {
    fn from(error: LayoutError) -> Self {
        let LayoutError::Absence { layout_name } = error;
        Self::Layout { layout_name }
    }
}

impl From<DecimalError> for OverlaySettingError {
    fn from(error: DecimalError) -> Self {
        match error {
            DecimalError::Infinity => Self::Infinity,
        }
    }
}

impl From<MagnitudeError> for OverlaySettingError {
    fn from(error: MagnitudeError) -> Self {
        let MagnitudeError::Sign { decimal } = error;
        let value = decimal.value();
        Self::Sign { value }
    }
}

impl fmt::Display for OverlaySettingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Layout { layout_name } => write!(
                formatter,
                "invalid layout: there is no layout {layout_name:?}, only qwerty and qwertz"
            ),
            Self::Infinity => write!(formatter, "invalid overlay value: the value is not finite"),
            Self::Sign { value } => write!(
                formatter,
                "invalid overlay size: {value} is not greater than zero"
            ),
        }
    }
}

impl core::error::Error for OverlaySettingError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_names_the_concept_that_fails() {
        let layout_name = String::from("dvorak");
        let errors = [
            OverlaySettingError::Layout { layout_name },
            OverlaySettingError::Infinity,
            OverlaySettingError::Sign { value: 0.0 },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            r#"invalid layout: there is no layout "dvorak", only qwerty and qwertz"#,
            "invalid overlay value: the value is not finite",
            "invalid overlay size: 0 is not greater than zero",
        ];
        assert_eq!(texts, expectation);
    }
}

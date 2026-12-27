use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use evglow_core_overlay::decimal::DecimalError;
use evglow_core_overlay::layout::LayoutError;
use evglow_core_overlay::magnitude::MagnitudeError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OverlaySettingError {
    Layout { error: LayoutError },
    Decimal { error: DecimalError },
    Magnitude { error: MagnitudeError },
}

impl Layer for OverlaySettingError {
    type Layer = ApplicationLayer;
}

impl From<LayoutError> for OverlaySettingError {
    fn from(error: LayoutError) -> Self {
        Self::Layout { error }
    }
}

impl From<DecimalError> for OverlaySettingError {
    fn from(error: DecimalError) -> Self {
        Self::Decimal { error }
    }
}

impl From<MagnitudeError> for OverlaySettingError {
    fn from(error: MagnitudeError) -> Self {
        Self::Magnitude { error }
    }
}

impl fmt::Display for OverlaySettingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Layout { error } => write!(formatter, "invalid layout: {error}"),
            Self::Decimal { error } => write!(formatter, "invalid overlay value: {error}"),
            Self::Magnitude { error } => write!(formatter, "invalid overlay size: {error}"),
        }
    }
}

impl core::error::Error for OverlaySettingError {}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_core_overlay::decimal::Decimal;

    #[test]
    fn an_error_names_the_concept_that_fails() {
        let layout_name = String::from("dvorak");
        let decimal = Decimal::default();
        let errors = [
            OverlaySettingError::from(LayoutError::Absence { layout_name }),
            OverlaySettingError::from(DecimalError::Infinity),
            OverlaySettingError::from(MagnitudeError::Sign { decimal }),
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

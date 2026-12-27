mod error;

pub use error::OverlaySettingError;

use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use evglow_core_overlay::Overlay;
use evglow_core_overlay::decimal::Decimal;
use evglow_core_overlay::layout::Layout;
use evglow_core_overlay::magnitude::Magnitude;
use evglow_core_overlay::position::Position;
use evglow_core_overlay::size::Size;
use std::fmt;

#[derive(Clone, Debug, PartialEq, PartialOrd, Default)]
pub struct OverlaySetting {
    maybe_layout_name: Option<String>,
    maybe_x_axis: Option<f64>,
    maybe_y_axis: Option<f64>,
    maybe_scale: Option<f64>,
    maybe_height: Option<f64>,
}

impl Layer for OverlaySetting {
    type Layer = ApplicationLayer;
}

impl OverlaySetting {
    pub(crate) fn merge_setting(self, fallback: Self) -> Self {
        let maybe_layout_name = self.maybe_layout_name.or(fallback.maybe_layout_name);
        let maybe_x_axis = self.maybe_x_axis.or(fallback.maybe_x_axis);
        let maybe_y_axis = self.maybe_y_axis.or(fallback.maybe_y_axis);
        let maybe_scale = self.maybe_scale.or(fallback.maybe_scale);
        let maybe_height = self.maybe_height.or(fallback.maybe_height);
        Self {
            maybe_layout_name,
            maybe_x_axis,
            maybe_y_axis,
            maybe_scale,
            maybe_height,
        }
    }

    pub fn try_compose_overlay(&self) -> Result<Overlay, OverlaySettingError> {
        let layout = self.try_parse_layout()?;
        let position = self.try_compose_position()?;
        let size = self.try_compose_size()?;
        Ok(Overlay::from((layout, position, size)))
    }

    fn try_parse_layout(&self) -> Result<Layout, OverlaySettingError> {
        self.maybe_layout_name
            .as_deref()
            .map_or(Ok(Layout::default()), str::parse)
            .map_err(OverlaySettingError::from)
    }

    fn try_compose_position(&self) -> Result<Position, OverlaySettingError> {
        let x_axis = Self::try_compose_axis(self.maybe_x_axis)?;
        let y_axis = Self::try_compose_axis(self.maybe_y_axis)?;
        Ok(Position::from((x_axis, y_axis)))
    }

    fn try_compose_axis(maybe_axis: Option<f64>) -> Result<Decimal, OverlaySettingError> {
        maybe_axis
            .map_or(Ok(Decimal::default()), Decimal::try_from)
            .map_err(OverlaySettingError::from)
    }

    fn try_compose_size(&self) -> Result<Size, OverlaySettingError> {
        match self.maybe_height {
            Some(height) => {
                Self::try_compose_magnitude(height).map(|magnitude| Size::Height { magnitude })
            }
            None => {
                let scale = self.maybe_scale.unwrap_or(Magnitude::UNIT);
                Self::try_compose_magnitude(scale).map(|magnitude| Size::Scale { magnitude })
            }
        }
    }

    fn try_compose_magnitude(value: f64) -> Result<Magnitude, OverlaySettingError> {
        Decimal::try_from(value)
            .map_err(OverlaySettingError::from)
            .and_then(|decimal| Magnitude::try_from(decimal).map_err(OverlaySettingError::from))
    }
}

impl
    From<(
        Option<String>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
    )> for OverlaySetting
{
    fn from(
        (maybe_layout_name, maybe_x_axis, maybe_y_axis, maybe_scale, maybe_height): (
            Option<String>,
            Option<f64>,
            Option<f64>,
            Option<f64>,
            Option<f64>,
        ),
    ) -> Self {
        Self {
            maybe_layout_name,
            maybe_x_axis,
            maybe_y_axis,
            maybe_scale,
            maybe_height,
        }
    }
}

impl fmt::Display for OverlaySetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            maybe_layout_name,
            maybe_x_axis,
            maybe_y_axis,
            maybe_scale,
            maybe_height,
        } = self;
        write!(
            formatter,
            "layout = {maybe_layout_name:?}, x = {maybe_x_axis:?}, y = {maybe_y_axis:?}, scale = {maybe_scale:?}, height = {maybe_height:?}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_core_overlay::decimal::DecimalError;
    use evglow_core_overlay::layout::LayoutError;
    use evglow_core_overlay::magnitude::MagnitudeError;
    use evglow_core_overlay::tests::fixture::{magnitude_factory, overlay_factory};

    mod fixture {
        use super::*;

        pub fn setting_factory(maybe_height: Option<f64>) -> OverlaySetting {
            let layout_name = Some(String::from("qwertz"));
            OverlaySetting::from((layout_name, None, Some(1860.0), Some(3.0), maybe_height))
        }
    }

    #[test]
    fn a_setting_precedes_its_fallback_value_by_value() {
        let setting = OverlaySetting::from((None, Some(4.0), None, None, Some(300.0)));

        let overlay_setting = setting.merge_setting(fixture::setting_factory(Some(100.0)));

        let expectation = r#"layout = Some("qwertz"), x = Some(4.0), y = Some(1860.0), scale = Some(3.0), height = Some(300.0)"#;
        assert_eq!(overlay_setting.to_string(), expectation);
    }

    #[test]
    fn a_height_precedes_a_scale() {
        let settings = [Some(300.0), None].map(fixture::setting_factory);

        let overlays = settings.map(|setting| setting.try_compose_overlay().unwrap());

        let height = Size::Height {
            magnitude: magnitude_factory(300.0),
        };
        let scale = Size::Scale {
            magnitude: magnitude_factory(3.0),
        };
        assert_eq!(overlays, [height, scale].map(overlay_factory));
    }

    #[test]
    fn an_empty_setting_is_the_overlay_of_the_defaults() {
        let overlay_setting = OverlaySetting::default();

        let overlay = overlay_setting.try_compose_overlay().unwrap();

        let magnitude = magnitude_factory(1.0);
        let size = Size::Scale { magnitude };
        let expectation = Overlay::from((Layout::Qwerty, Position::default(), size));
        assert_eq!(overlay, expectation);
    }

    #[test]
    fn a_value_outside_its_concept_is_an_error() {
        let layout_name = String::from("dvorak");
        let settings = [
            OverlaySetting::from((Some(layout_name.clone()), None, None, None, None)),
            OverlaySetting::from((None, Some(f64::NAN), None, None, None)),
            OverlaySetting::from((None, None, Some(f64::NAN), None, None)),
            OverlaySetting::from((None, None, None, Some(0.0), None)),
            OverlaySetting::from((None, None, None, None, Some(f64::NAN))),
        ];

        let outcomes = settings.map(|setting| setting.try_compose_overlay());

        let decimal = Decimal::default();
        let infinity = OverlaySettingError::from(DecimalError::Infinity);
        let expectation = [
            OverlaySettingError::from(LayoutError::Absence { layout_name }),
            infinity.clone(),
            infinity.clone(),
            OverlaySettingError::from(MagnitudeError::Sign { decimal }),
            infinity,
        ];
        assert_eq!(outcomes, expectation.map(Err));
    }
}

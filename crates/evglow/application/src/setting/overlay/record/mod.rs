use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_overlay::Overlay;
use evglow_core_overlay::magnitude::Magnitude;
use evglow_core_overlay::size::Size;

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OverlayRecord {
    layout_name: String,
    x_axis: f64,
    y_axis: f64,
    scale: f64,
    maybe_height: Option<f64>,
}

impl Layer for OverlayRecord {
    type Layer = ApplicationLayer;
}

impl OverlayRecord {
    pub fn layout_name(&self) -> &str {
        &self.layout_name
    }

    pub fn x_axis(&self) -> f64 {
        self.x_axis
    }

    pub fn y_axis(&self) -> f64 {
        self.y_axis
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn maybe_height(&self) -> Option<f64> {
        self.maybe_height
    }
}

impl From<Overlay> for OverlayRecord {
    fn from(overlay: Overlay) -> Self {
        let layout_name = overlay.layout().to_string();
        let position = overlay.position();
        let x_axis = position.x_axis().value();
        let y_axis = position.y_axis().value();
        let (scale, maybe_height) = match overlay.size() {
            Size::Scale { magnitude } => (magnitude.decimal().value(), None),
            Size::Height { magnitude } => (Magnitude::UNIT, Some(magnitude.decimal().value())),
        };
        Self {
            layout_name,
            x_axis,
            y_axis,
            scale,
            maybe_height,
        }
    }
}

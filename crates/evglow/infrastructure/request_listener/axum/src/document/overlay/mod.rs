use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evglow_core_overlay::Overlay;
use evglow_core_overlay::magnitude::Magnitude;
use evglow_core_overlay::size::Size;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, PartialOrd, Serialize)]
pub(crate) struct OverlayDocument {
    layout: String,
    #[serde(rename = "x")]
    x_axis: f64,
    #[serde(rename = "y")]
    y_axis: f64,
    scale: f64,
    #[serde(rename = "height")]
    maybe_height: Option<f64>,
}

impl Layer for OverlayDocument {
    type Layer = InfrastructureLayer;
}

impl From<Overlay> for OverlayDocument {
    fn from(overlay: Overlay) -> Self {
        let layout = overlay.layout().to_string();
        let position = overlay.position();
        let x_axis = position.x_axis().value();
        let y_axis = position.y_axis().value();
        let (scale, maybe_height) = match overlay.size() {
            Size::Scale { magnitude } => (magnitude.decimal().value(), None),
            Size::Height { magnitude } => (Magnitude::UNIT, Some(magnitude.decimal().value())),
        };
        Self {
            layout,
            x_axis,
            y_axis,
            scale,
            maybe_height,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_core_overlay::tests::fixture::{magnitude_factory, overlay_factory};
    use serde_json::json;

    #[test]
    fn a_scale_and_a_height_are_documents() {
        let magnitude = magnitude_factory(300.0);
        let sizes = [Size::Scale { magnitude }, Size::Height { magnitude }];

        let documents = sizes
            .map(overlay_factory)
            .map(OverlayDocument::from)
            .map(|document| json!(document));

        let scale = json!({"layout": "qwertz", "x": 0.0, "y": 1860.0, "scale": 300.0, "height": null});
        let height = json!({"layout": "qwertz", "x": 0.0, "y": 1860.0, "scale": 1.0, "height": 300.0});
        assert_eq!(documents, [scale, height]);
    }
}

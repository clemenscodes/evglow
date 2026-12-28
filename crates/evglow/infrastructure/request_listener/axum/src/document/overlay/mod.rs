use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::setting::overlay::record::OverlayRecord;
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

impl From<OverlayRecord> for OverlayDocument {
    fn from(overlay_record: OverlayRecord) -> Self {
        let layout = String::from(overlay_record.layout_name());
        let x_axis = overlay_record.x_axis();
        let y_axis = overlay_record.y_axis();
        let scale = overlay_record.scale();
        let maybe_height = overlay_record.maybe_height();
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
    use evglow_application::setting::overlay::OverlaySetting;
    use serde_json::json;

    #[test]
    fn a_scale_and_a_height_are_documents() {
        let layout_name = Some(String::from("qwertz"));
        let y_axis = Some(1860.0);
        let settings = [(Some(300.0), None), (None, Some(300.0))].map(|(scale, height)| {
            OverlaySetting::from((layout_name.clone(), None, y_axis, scale, height))
        });

        let documents = settings
            .map(|setting| setting.try_compose_overlay().unwrap())
            .map(OverlayDocument::from)
            .map(|document| json!(document));

        let scale = json!({"layout": "qwertz", "x": 0.0, "y": 1860.0, "scale": 300.0, "height": null});
        let height = json!({"layout": "qwertz", "x": 0.0, "y": 1860.0, "scale": 1.0, "height": 300.0});
        assert_eq!(documents, [scale, height]);
    }
}

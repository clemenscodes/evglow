use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::window_focus::record::WindowRecord;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize)]
#[serde(default)]
pub(crate) struct WindowDocument {
    class: String,
    title: String,
}

impl Layer for WindowDocument {
    type Layer = InfrastructureLayer;
}

impl From<WindowDocument> for WindowRecord {
    fn from(document: WindowDocument) -> Self {
        let WindowDocument { class, title } = document;
        Self::from((class, title))
    }
}

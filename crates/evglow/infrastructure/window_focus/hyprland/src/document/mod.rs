use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evglow_core_window::Window;
use evglow_core_window::class::WindowClass;
use evglow_core_window::title::WindowTitle;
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

impl From<WindowDocument> for Window {
    fn from(document: WindowDocument) -> Self {
        let WindowDocument { class, title } = document;
        let window_class = WindowClass::from(class);
        let window_title = WindowTitle::from(title);
        Self::from((window_class, window_title))
    }
}

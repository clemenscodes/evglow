use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::setting::Setting;
use evglow_application::setting::device::DeviceSetting;
use evglow_application::setting::overlay::OverlaySetting;
use evglow_application::setting::window::WindowSetting;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, PartialOrd, Default, Deserialize)]
#[serde(default)]
pub(crate) struct SettingDocument {
    #[serde(rename = "device-paths")]
    device_paths: Vec<String>,
    #[serde(rename = "device-names")]
    device_names: Vec<String>,
    #[serde(rename = "class")]
    maybe_class_pattern: Option<String>,
    #[serde(rename = "title")]
    maybe_title_pattern: Option<String>,
    #[serde(rename = "layout")]
    maybe_layout_name: Option<String>,
    #[serde(rename = "x")]
    maybe_x_axis: Option<f64>,
    #[serde(rename = "y")]
    maybe_y_axis: Option<f64>,
    #[serde(rename = "scale")]
    maybe_scale: Option<f64>,
    #[serde(rename = "height")]
    maybe_height: Option<f64>,
    #[serde(rename = "port")]
    maybe_port: Option<u16>,
    #[serde(rename = "log")]
    maybe_log_path: Option<PathBuf>,
}

impl Layer for SettingDocument {
    type Layer = InfrastructureLayer;
}

impl From<SettingDocument> for Setting {
    fn from(document: SettingDocument) -> Self {
        let device_setting = DeviceSetting::from((document.device_paths, document.device_names));
        let window_setting = WindowSetting::from((
            document.maybe_class_pattern,
            document.maybe_title_pattern,
        ));
        let overlay_setting = OverlaySetting::from((
            document.maybe_layout_name,
            document.maybe_x_axis,
            document.maybe_y_axis,
            document.maybe_scale,
            document.maybe_height,
        ));
        Self::from((
            device_setting,
            window_setting,
            overlay_setting,
            document.maybe_port,
            document.maybe_log_path,
        ))
    }
}

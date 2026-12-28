use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_device::fragment::NameFragment;
use evglow_core_device::path::DevicePath;
use evglow_core_device::selection::DeviceSelection;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct DeviceSetting {
    device_paths: Vec<String>,
    device_names: Vec<String>,
}

impl Layer for DeviceSetting {
    type Layer = ApplicationLayer;
}

impl DeviceSetting {
    pub(crate) fn merge_setting(self, fallback: Self) -> Self {
        let device_paths = Self::choose_texts(self.device_paths, fallback.device_paths);
        let device_names = Self::choose_texts(self.device_names, fallback.device_names);
        Self {
            device_paths,
            device_names,
        }
    }

    pub(crate) fn compose_selection(&self) -> DeviceSelection {
        let device_paths = self
            .device_paths
            .iter()
            .cloned()
            .map(DevicePath::from)
            .collect();
        let name_fragments = self
            .device_names
            .iter()
            .cloned()
            .map(NameFragment::from)
            .collect();
        DeviceSelection::from((device_paths, name_fragments))
    }

    fn choose_texts(texts: Vec<String>, fallback: Vec<String>) -> Vec<String> {
        if texts.is_empty() {
            return fallback;
        }
        texts
    }
}

impl From<(Vec<String>, Vec<String>)> for DeviceSetting {
    fn from((device_paths, device_names): (Vec<String>, Vec<String>)) -> Self {
        Self {
            device_paths,
            device_names,
        }
    }
}

impl fmt::Display for DeviceSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            device_paths,
            device_names,
        } = self;
        write!(
            formatter,
            "device-paths = {device_paths:?}, device-names = {device_names:?}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_precedes_its_fallback_list_by_list() {
        let device_paths = vec![String::from("/dev/input/event4")];
        let device_names = vec![String::from("xremap")];
        let fallback_paths = vec![String::from("/dev/input/event9")];
        let setting = DeviceSetting::from((device_paths.clone(), Vec::new()));
        let fallback = DeviceSetting::from((fallback_paths, device_names.clone()));

        let device_setting = setting.merge_setting(fallback);

        let expectation = DeviceSetting::from((device_paths, device_names));
        assert_eq!(device_setting, expectation);
        let text = r#"device-paths = ["/dev/input/event4"], device-names = ["xremap"]"#;
        assert_eq!(device_setting.to_string(), text);
    }

    #[test]
    fn a_setting_composes_the_selection_of_its_devices() {
        let path = String::from("/dev/input/event4");
        let name = String::from("xremap");
        let device_setting = DeviceSetting::from((vec![path.clone()], vec![name.clone()]));

        let selection = device_setting.compose_selection();

        let device_paths = vec![DevicePath::from(path)];
        let name_fragments = vec![NameFragment::from(name)];
        let expectation = DeviceSelection::from((device_paths, name_fragments));
        assert_eq!(selection, expectation);
    }
}

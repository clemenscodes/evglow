mod document;
mod error;

pub use error::SettingRepositoryError;

use document::SettingDocument;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::setting_repository;
use evglow_application::setting::Setting;
use std::fs::read_to_string;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct SettingRepository;

impl Layer for SettingRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for SettingRepository {}

impl Port for SettingRepository {}

impl DrivenPort for SettingRepository {}

impl setting_repository::SettingRepository for SettingRepository {
    type SettingRepositoryError = SettingRepositoryError;

    fn try_read_setting(&self, path: &Path) -> Result<Setting, Self::SettingRepositoryError> {
        let text = read_to_string(path).map_err(|error| {
            let path = path.to_path_buf();
            SettingRepositoryError::File { path, error }
        })?;
        toml::from_str::<SettingDocument>(&text)
            .map(Setting::from)
            .map_err(|error| {
                let path = path.to_path_buf();
                SettingRepositoryError::Syntax { path, error }
            })
    }
}

impl From<()> for SettingRepository {
    fn from(_: ()) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::setting_repository::SettingRepository as _;
    use evglow_application::setting::device::DeviceSetting;
    use evglow_application::setting::overlay::OverlaySetting;
    use evglow_application::setting::window::WindowSetting;
    use std::path::PathBuf;

    mod fixture {
        use super::*;

        pub fn path_factory(file: &str) -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/assets/fixtures")
                .join(file)
        }
    }

    #[test]
    fn a_file_is_read_into_its_setting() {
        let path = fixture::path_factory("evglow.toml");

        let setting = SettingRepository::from(()).try_read_setting(&path).unwrap();

        let device_paths = vec![String::from("/dev/input/event4")];
        let device_names = vec![String::from("xremap")];
        let class_pattern = Some(String::from("gamescope"));
        let title_pattern = Some(String::from("Counter-Strike 2"));
        let layout_name = Some(String::from("qwertz"));
        let maybe_log_path = Some(PathBuf::from("/tmp/evglow.log"));
        let expectation = Setting::from((
            DeviceSetting::from((device_paths, device_names)),
            WindowSetting::from((class_pattern, title_pattern)),
            OverlaySetting::from((layout_name, Some(0.0), Some(1860.0), Some(3.0), Some(300.0))),
            Some(7331),
            maybe_log_path,
        ));
        assert_eq!(setting, expectation);
    }

    #[test]
    fn an_empty_file_is_the_empty_setting() {
        let path = Path::new("/dev/null");

        let setting = SettingRepository.try_read_setting(path).unwrap();

        assert_eq!(setting, Setting::default());
    }

    #[test]
    fn an_absent_file_and_a_broken_file_are_errors() {
        let paths = ["absent.toml", "broken.toml"].map(fixture::path_factory);

        let errors = paths.map(|path| SettingRepository.try_read_setting(&path).unwrap_err());

        let texts = errors.map(|error| error.to_string());
        assert!(texts[0].starts_with("cannot read the config file "));
        assert!(texts[1].starts_with("cannot parse the config file "));
    }
}

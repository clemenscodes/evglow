use crate::setting::Setting;
use core::error::Error;
use domain_driven_design_application::port::DrivenPort;
use std::path::Path;

pub trait SettingRepository: DrivenPort {
    type SettingRepositoryError: Error + Send + Sync + 'static;

    fn try_read_setting(&self, path: &Path) -> Result<Setting, Self::SettingRepositoryError>;
}

pub mod device;
pub mod overlay;
pub mod window;

use device::DeviceSetting;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use evglow_core_device::selection::DeviceSelection;
use evglow_core_overlay::Overlay;
use overlay::{OverlaySetting, OverlaySettingError};
use std::fmt;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use window::WindowSetting;

#[derive(Clone, Debug, PartialEq, PartialOrd, Default)]
pub struct Setting {
    device_setting: DeviceSetting,
    window_setting: WindowSetting,
    overlay_setting: OverlaySetting,
    maybe_port: Option<u16>,
    maybe_log_path: Option<PathBuf>,
}

impl Layer for Setting {
    type Layer = ApplicationLayer;
}

impl Setting {
    const DEFAULT_PORT: u16 = 7331;

    pub fn window_setting(&self) -> &WindowSetting {
        &self.window_setting
    }

    pub fn maybe_log_path(&self) -> Option<&Path> {
        self.maybe_log_path.as_deref()
    }

    pub fn merge_setting(self, fallback: Self) -> Self {
        let device_setting = self.device_setting.merge_setting(fallback.device_setting);
        let window_setting = self.window_setting.merge_setting(fallback.window_setting);
        let overlay_setting = self.overlay_setting.merge_setting(fallback.overlay_setting);
        let maybe_port = self.maybe_port.or(fallback.maybe_port);
        let maybe_log_path = self.maybe_log_path.or(fallback.maybe_log_path);
        Self {
            device_setting,
            window_setting,
            overlay_setting,
            maybe_port,
            maybe_log_path,
        }
    }

    pub fn compose_selection(&self) -> DeviceSelection {
        self.device_setting.compose_selection()
    }

    pub fn try_compose_overlay(&self) -> Result<Overlay, OverlaySettingError> {
        self.overlay_setting.try_compose_overlay()
    }

    pub fn compose_socket_address(&self) -> SocketAddr {
        let port = self.maybe_port.unwrap_or(Self::DEFAULT_PORT);
        SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))
    }
}

impl
    From<(
        DeviceSetting,
        WindowSetting,
        OverlaySetting,
        Option<u16>,
        Option<PathBuf>,
    )> for Setting
{
    fn from(
        (device_setting, window_setting, overlay_setting, maybe_port, maybe_log_path): (
            DeviceSetting,
            WindowSetting,
            OverlaySetting,
            Option<u16>,
            Option<PathBuf>,
        ),
    ) -> Self {
        Self {
            device_setting,
            window_setting,
            overlay_setting,
            maybe_port,
            maybe_log_path,
        }
    }
}

impl fmt::Display for Setting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            device_setting,
            window_setting,
            overlay_setting,
            maybe_port,
            maybe_log_path,
        } = self;
        write!(
            formatter,
            "port = {maybe_port:?}, {overlay_setting}, {device_setting}, {window_setting}, log = {maybe_log_path:?}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_precedes_its_fallback() {
        let names = vec![String::from("xremap")];
        let title_pattern = Some(String::from("Counter-Strike 2"));
        let maybe_log_path = Some(PathBuf::from("/tmp/evglow.log"));
        let setting = Setting::from((
            DeviceSetting::from((Vec::new(), names)),
            WindowSetting::default(),
            OverlaySetting::default(),
            Some(8000),
            None,
        ));
        let fallback = Setting::from((
            DeviceSetting::default(),
            WindowSetting::from((None, title_pattern)),
            OverlaySetting::default(),
            Some(9000),
            maybe_log_path,
        ));

        let setting = setting.merge_setting(fallback);

        let socket_address = SocketAddr::from(([0, 0, 0, 0], 8000));
        assert_eq!(setting.compose_socket_address(), socket_address);
        assert_eq!(setting.maybe_log_path(), Some(Path::new("/tmp/evglow.log")));
        let window_setting = setting.window_setting();
        assert_eq!(
            window_setting.maybe_title_pattern(),
            Some("Counter-Strike 2")
        );
        let text = r#"port = Some(8000), layout = None, x = None, y = None, scale = None, height = None, device-paths = [], device-names = ["xremap"], class = (unset), title = Counter-Strike 2, log = Some("/tmp/evglow.log")"#;
        assert_eq!(setting.to_string(), text);
    }

    #[test]
    fn an_empty_setting_has_the_default_port_the_default_overlay_and_no_device() {
        let setting = Setting::default();

        let socket_address = setting.compose_socket_address();
        let selection = setting.compose_selection();
        let outcome = setting.try_compose_overlay();

        assert_eq!(socket_address.port(), Setting::DEFAULT_PORT);
        assert_eq!(selection, DeviceSelection::default());
        assert!(outcome.is_ok());
    }
}

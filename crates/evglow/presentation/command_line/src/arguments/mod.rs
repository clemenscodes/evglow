use clap::Parser;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use evglow_application::setting::Setting;
use evglow_application::setting::device::DeviceSetting;
use evglow_application::setting::overlay::OverlaySetting;
use evglow_application::setting::window::WindowSetting;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, PartialOrd, Default, Parser)]
#[command(
    name = "evglow",
    about = "Broadcast live key-press state from the Linux kernel to the browser"
)]
pub(crate) struct Arguments {
    #[arg(
        short = 'c',
        long = "config",
        value_name = "PATH",
        help = "Path to a TOML config file. Flags take precedence over file values"
    )]
    maybe_setting_path: Option<PathBuf>,

    #[arg(
        long = "device-path",
        value_name = "PATH",
        help = "Watch this exact /dev/input path (repeatable; skips auto-detection)"
    )]
    device_paths: Vec<String>,

    #[arg(
        long = "device-name",
        value_name = "NAME",
        help = "Watch every device whose name contains NAME (case-insensitive, repeatable), such as xremap"
    )]
    device_names: Vec<String>,

    #[arg(
        short = 'l',
        long = "list-devices",
        help = "Print all input devices and exit"
    )]
    listing: bool,

    #[arg(
        short = 'p',
        long = "port",
        value_name = "PORT",
        help = "Port to listen on [default: 7331]"
    )]
    maybe_port: Option<u16>,

    #[arg(
        short = 'L',
        long = "layout",
        value_name = "LAYOUT",
        help = "Keyboard layout of the page: qwerty, qwertz [default: qwerty]"
    )]
    maybe_layout_name: Option<String>,

    #[arg(
        long = "class",
        value_name = "PATTERN",
        help = "Only broadcast keys while the class of the focused window matches PATTERN, a regular expression. Together with --title both have to match. Requires Hyprland"
    )]
    maybe_class_pattern: Option<String>,

    #[arg(
        long = "title",
        value_name = "PATTERN",
        help = "Only broadcast keys while the title of the focused window matches PATTERN, a regular expression. Together with --class both have to match. Requires Hyprland"
    )]
    maybe_title_pattern: Option<String>,

    #[arg(
        long = "x",
        value_name = "PX",
        help = "Horizontal pixel offset of the keyboard in the overlay of OBS"
    )]
    maybe_x_axis: Option<f64>,

    #[arg(
        long = "y",
        value_name = "PX",
        help = "Vertical pixel offset of the keyboard in the overlay of OBS"
    )]
    maybe_y_axis: Option<f64>,

    #[arg(
        long = "scale",
        value_name = "FACTOR",
        help = "Scale factor of the keyboard in the overlay of OBS [default: 1.0]"
    )]
    maybe_scale: Option<f64>,

    #[arg(
        long = "height",
        value_name = "PX",
        help = "Height of the keyboard in pixels in the overlay of OBS. It overrides --scale"
    )]
    maybe_height: Option<f64>,

    #[arg(
        long = "log",
        value_name = "PATH",
        help = "Append the log to this file in addition to stderr"
    )]
    maybe_log_path: Option<PathBuf>,
}

impl Layer for Arguments {
    type Layer = PresentationLayer;
}

impl Arguments {
    pub(crate) fn is_listing(&self) -> bool {
        self.listing
    }

    pub(crate) fn maybe_setting_path(&self) -> Option<&Path> {
        self.maybe_setting_path.as_deref()
    }
}

impl From<Arguments> for Setting {
    fn from(arguments: Arguments) -> Self {
        let device_setting = DeviceSetting::from((arguments.device_paths, arguments.device_names));
        let window_setting = WindowSetting::from((
            arguments.maybe_class_pattern,
            arguments.maybe_title_pattern,
        ));
        let overlay_setting = OverlaySetting::from((
            arguments.maybe_layout_name,
            arguments.maybe_x_axis,
            arguments.maybe_y_axis,
            arguments.maybe_scale,
            arguments.maybe_height,
        ));
        Self::from((
            device_setting,
            window_setting,
            overlay_setting,
            arguments.maybe_port,
            arguments.maybe_log_path,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flag_reaches_the_setting() {
        let texts = "evglow -c /etc/evglow.toml --device-path /dev/input/event4 --device-name xremap -l -p 8000 -L qwertz --class gamescope --title game --x 1 --y 2 --scale 3 --height 4 --log /tmp/evglow.log";

        let arguments = Arguments::parse_from(texts.split(' '));

        assert!(arguments.is_listing());
        let setting_path = Path::new("/etc/evglow.toml");
        assert_eq!(arguments.maybe_setting_path(), Some(setting_path));
        let device_paths = vec![String::from("/dev/input/event4")];
        let device_names = vec![String::from("xremap")];
        let class_pattern = Some(String::from("gamescope"));
        let title_pattern = Some(String::from("game"));
        let layout_name = Some(String::from("qwertz"));
        let expectation = Setting::from((
            DeviceSetting::from((device_paths, device_names)),
            WindowSetting::from((class_pattern, title_pattern)),
            OverlaySetting::from((layout_name, Some(1.0), Some(2.0), Some(3.0), Some(4.0))),
            Some(8000),
            Some(PathBuf::from("/tmp/evglow.log")),
        ));
        assert_eq!(Setting::from(arguments), expectation);
    }
}

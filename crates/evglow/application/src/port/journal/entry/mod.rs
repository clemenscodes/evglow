use crate::port::journal::severity::Severity;
use crate::setting::Setting;
use core::error::Error;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::net::SocketAddr;

#[derive(Clone, Debug, Copy)]
pub enum JournalEntry<'entry> {
    Setting {
        setting: &'entry Setting,
    },
    Address {
        socket_address: SocketAddr,
    },
    Observation {
        device_name: &'entry str,
        device_path: &'entry str,
    },
    FragmentAbsence {
        name_fragment: &'entry str,
    },
    DeviceError {
        device_path: &'entry str,
        error: &'entry dyn Error,
    },
    StrokeError {
        device_name: &'entry str,
        error: &'entry dyn Error,
    },
    Publicity,
    Privacy,
    CompositorAbsence,
    CompositorError {
        error: &'entry dyn Error,
    },
    ChannelError {
        error: &'entry dyn Error,
    },
    ProgramError {
        error: &'entry dyn Error,
    },
}

impl Layer for JournalEntry<'_> {
    type Layer = ApplicationLayer;
}

impl JournalEntry<'_> {
    pub fn severity(&self) -> Severity {
        match self {
            Self::Setting { .. } => Severity::Information,
            Self::Address { .. } => Severity::Information,
            Self::Observation { .. } => Severity::Information,
            Self::Publicity => Severity::Information,
            Self::Privacy => Severity::Information,
            Self::FragmentAbsence { .. } => Severity::Caution,
            Self::DeviceError { .. } => Severity::Caution,
            Self::CompositorAbsence => Severity::Caution,
            Self::StrokeError { .. } => Severity::Fault,
            Self::CompositorError { .. } => Severity::Fault,
            Self::ChannelError { .. } => Severity::Fault,
            Self::ProgramError { .. } => Severity::Fault,
        }
    }
}

impl fmt::Display for JournalEntry<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setting { setting } => write!(formatter, "config: {setting}"),
            Self::Address { socket_address } => write!(
                formatter,
                "UI on http://{socket_address}, WebSocket on ws://{socket_address}/ws"
            ),
            Self::Observation {
                device_name,
                device_path,
            } => write!(formatter, "watching {device_name:?} ({device_path})"),
            Self::FragmentAbsence { name_fragment } => write!(
                formatter,
                r#"--device-name "{name_fragment}" matched no devices"#
            ),
            Self::DeviceError { device_path, error } => {
                write!(formatter, "cannot open {device_path}: {error}")
            }
            Self::StrokeError { device_name, error } => {
                write!(formatter, "read error on {device_name:?}: {error}")
            }
            Self::Publicity => write!(formatter, "active, resuming key events"),
            Self::Privacy => write!(formatter, "privacy mode, suppressing key events"),
            Self::CompositorAbsence => write!(
                formatter,
                "Hyprland IPC not available, the window filter is disabled"
            ),
            Self::CompositorError { error } => write!(formatter, "{error}, reconnecting"),
            Self::ChannelError { error } => write!(formatter, "{error}"),
            Self::ProgramError { error } => write!(formatter, "{error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_has_a_severity_and_a_text() {
        let setting = Setting::default();
        let socket_address = SocketAddr::from(([0, 0, 0, 0], 7331));
        let device_path = "/dev/input/event4";
        let device_name = "xremap";
        let name_fragment = "razer";
        let error: &dyn Error = &fmt::Error;
        let entries = [
            JournalEntry::Setting { setting: &setting },
            JournalEntry::Address { socket_address },
            JournalEntry::Observation {
                device_name,
                device_path,
            },
            JournalEntry::Publicity,
            JournalEntry::Privacy,
            JournalEntry::FragmentAbsence { name_fragment },
            JournalEntry::DeviceError { device_path, error },
            JournalEntry::CompositorAbsence,
            JournalEntry::StrokeError { device_name, error },
            JournalEntry::CompositorError { error },
            JournalEntry::ChannelError { error },
            JournalEntry::ProgramError { error },
        ];

        let severities = entries.map(|entry| entry.severity());
        let texts = entries.map(|entry| entry.to_string());

        assert_eq!(severities[..5], [Severity::Information; 5]);
        assert_eq!(severities[5..8], [Severity::Caution; 3]);
        assert_eq!(severities[8..], [Severity::Fault; 4]);
        assert_eq!(texts[0], format!("config: {setting}"));
        let expectation = [
            "UI on http://0.0.0.0:7331, WebSocket on ws://0.0.0.0:7331/ws".to_owned(),
            r#"watching "xremap" (/dev/input/event4)"#.to_owned(),
            "active, resuming key events".to_owned(),
            "privacy mode, suppressing key events".to_owned(),
            r#"--device-name "razer" matched no devices"#.to_owned(),
            format!("cannot open /dev/input/event4: {error}"),
            "Hyprland IPC not available, the window filter is disabled".to_owned(),
            format!(r#"read error on "xremap": {error}"#),
            format!("{error}, reconnecting"),
            format!("{error}"),
            format!("{error}"),
        ];
        assert_eq!(texts[1..], expectation);
    }
}

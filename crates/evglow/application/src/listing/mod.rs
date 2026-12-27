use crate::port::device_hub::DeviceHub;
use domain_driven_design_core::entity::Entity;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use evglow_core_device::Device;
use evglow_core_device::kind::DeviceKind;
use evglow_core_device::name::DeviceName;
use evglow_core_device::physical_path::PhysicalPath;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceListing {
    devices: Vec<Device>,
}

impl Layer for DeviceListing {
    type Layer = ApplicationLayer;
}

impl DeviceListing {
    const RULE_WIDTH: usize = 85;
    const ABSENT_NAME: &'static str = "<unknown>";
    const ABSENT_PATH: &'static str = "(none)";

    fn compose_line(device: &Device) -> String {
        let device_path = device.identity().text();
        let name = device
            .maybe_name()
            .map_or(Self::ABSENT_NAME, DeviceName::text);
        let physical_path = device
            .maybe_physical_path()
            .map_or_else(|| String::from(Self::ABSENT_PATH), PhysicalPath::to_string);
        let hint = match device.device_kind() {
            DeviceKind::Keyboard => "  ← keyboard",
            DeviceKind::Peripheral => "",
        };
        format!("{device_path:<28} {name:<40} {physical_path}{hint}")
    }
}

impl<DeviceHubType: DeviceHub> From<&DeviceHubType> for DeviceListing {
    fn from(device_hub: &DeviceHubType) -> Self {
        let devices = device_hub.read_devices().collect();
        Self { devices }
    }
}

impl fmt::Display for DeviceListing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let title = format!("{:<28} {:<40} PHYSICAL PATH", "PATH", "NAME");
        let rule = "-".repeat(Self::RULE_WIDTH);
        let lines = self.devices.iter().map(Self::compose_line);
        let text = [title, rule].into_iter().chain(lines).collect::<Vec<_>>();
        write!(formatter, "{}", text.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::device_hub::tests::fixture::DeviceHub;
    use evglow_core_device::path::DevicePath;
    use evglow_core_device::tests::fixture::device_factory;

    #[test]
    fn a_listing_is_a_table_that_marks_every_keyboard() {
        let device = device_factory("/dev/input/event3", "Wooting", "usb/input0");
        let path = DevicePath::from(String::from("/dev/input/event4"));
        let peripheral = Device::from((path, DeviceKind::Peripheral, None, None));
        let device_hub = DeviceHub::from(vec![device, peripheral]);

        let listing = DeviceListing::from(&device_hub);

        let text = listing.to_string();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[0],
            "PATH                         NAME                                     PHYSICAL PATH"
        );
        assert_eq!(lines[1].len(), DeviceListing::RULE_WIDTH);
        assert_eq!(
            lines[2],
            "/dev/input/event3            Wooting                                  usb/input0  ← keyboard"
        );
        assert_eq!(
            lines[3],
            "/dev/input/event4            <unknown>                                (none)"
        );
    }
}

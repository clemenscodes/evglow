use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_device::Device;
use evglow_core_device::kind::DeviceKind;
use evglow_core_device::name::DeviceName;
use evglow_core_device::path::DevicePath;
use evglow_core_device::physical_path::PhysicalPath;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceRecord {
    device_path: String,
    keyboard: bool,
    maybe_name: Option<String>,
    maybe_physical_path: Option<String>,
}

impl Layer for DeviceRecord {
    type Layer = ApplicationLayer;
}

impl DeviceRecord {
    pub fn device_path(&self) -> &str {
        &self.device_path
    }

    pub fn is_keyboard(&self) -> bool {
        self.keyboard
    }

    pub fn maybe_name(&self) -> Option<&str> {
        self.maybe_name.as_deref()
    }

    pub fn maybe_physical_path(&self) -> Option<&str> {
        self.maybe_physical_path.as_deref()
    }
}

impl From<(String, bool, Option<String>, Option<String>)> for DeviceRecord {
    fn from(
        (device_path, keyboard, maybe_name, maybe_physical_path): (
            String,
            bool,
            Option<String>,
            Option<String>,
        ),
    ) -> Self {
        Self {
            device_path,
            keyboard,
            maybe_name,
            maybe_physical_path,
        }
    }
}

impl From<DeviceRecord> for Device {
    fn from(device_record: DeviceRecord) -> Self {
        let DeviceRecord {
            device_path,
            keyboard,
            maybe_name,
            maybe_physical_path,
        } = device_record;
        let device_kind = if keyboard {
            DeviceKind::Keyboard
        } else {
            DeviceKind::Peripheral
        };
        Self::from((
            DevicePath::from(device_path),
            device_kind,
            maybe_name.map(DeviceName::from),
            maybe_physical_path.map(PhysicalPath::from),
        ))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use domain_driven_design_application::entity::Entity;

    pub(crate) mod fixture {
        use crate::port::device_hub::record::DeviceRecord;

        pub(crate) fn record_factory(path: &str, keyboard: bool) -> DeviceRecord {
            let device_path = String::from(path);
            let maybe_name = Some(String::from("Wooting"));
            let maybe_physical_path = Some(String::from("usb/input0"));
            DeviceRecord::from((device_path, keyboard, maybe_name, maybe_physical_path))
        }
    }

    #[test]
    fn a_record_becomes_the_device_it_describes() {
        let device_records = [true, false]
            .map(|keyboard| fixture::record_factory("/dev/input/event3", keyboard));

        let devices = device_records.map(Device::from);

        let device_kinds = devices.each_ref().map(Device::device_kind);
        assert_eq!(device_kinds, [DeviceKind::Keyboard, DeviceKind::Peripheral]);
        let device = &devices[0];
        assert_eq!(device.identity().text(), "/dev/input/event3");
        assert_eq!(device.maybe_name().map(DeviceName::text), Some("Wooting"));
        let physical_path = PhysicalPath::from(String::from("usb/input0"));
        assert_eq!(device.maybe_physical_path(), Some(&physical_path));
    }
}

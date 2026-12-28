#![no_std]

extern crate alloc;

pub mod choice;
pub mod fragment;
pub mod kind;
pub mod name;
pub mod path;
pub mod physical_path;
pub mod selection;
pub mod specification;

use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use kind::DeviceKind;
use name::DeviceName;
use path::DevicePath;
use physical_path::PhysicalPath;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Device {
    device_path: DevicePath,
    device_kind: DeviceKind,
    maybe_name: Option<DeviceName>,
    maybe_physical_path: Option<PhysicalPath>,
}

impl Layer for Device {
    type Layer = DomainLayer;
}

impl Entity for Device {
    type Identity = DevicePath;

    fn identity(&self) -> &Self::Identity {
        &self.device_path
    }
}

impl Device {
    pub fn device_kind(&self) -> DeviceKind {
        self.device_kind
    }

    pub fn maybe_name(&self) -> Option<&DeviceName> {
        self.maybe_name.as_ref()
    }

    pub fn maybe_physical_path(&self) -> Option<&PhysicalPath> {
        self.maybe_physical_path.as_ref()
    }
}

impl
    From<(
        DevicePath,
        DeviceKind,
        Option<DeviceName>,
        Option<PhysicalPath>,
    )> for Device
{
    fn from(
        (device_path, device_kind, maybe_name, maybe_physical_path): (
            DevicePath,
            DeviceKind,
            Option<DeviceName>,
            Option<PhysicalPath>,
        ),
    ) -> Self {
        Self {
            device_path,
            device_kind,
            maybe_name,
            maybe_physical_path,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::string::ToString;

    mod fixture {
        use crate::Device;
        use crate::kind::DeviceKind;
        use crate::name::DeviceName;
        use crate::path::DevicePath;
        use crate::physical_path::PhysicalPath;
        use alloc::string::String;

        pub fn device_factory(path: &str, name: &str, physical_path: &str) -> Device {
            let device_path = DevicePath::from(String::from(path));
            let maybe_name = Some(DeviceName::from(String::from(name)));
            let maybe_physical_path = Some(PhysicalPath::from(String::from(physical_path)));
            Device::from((
                device_path,
                DeviceKind::Keyboard,
                maybe_name,
                maybe_physical_path,
            ))
        }
    }

    #[test]
    fn a_device_is_identified_by_its_path() {
        let device = fixture::device_factory("/dev/input/event3", "Wooting", "usb/input0");

        let device_path = device.identity();

        assert_eq!(device_path.text(), "/dev/input/event3");
        assert_eq!(device.device_kind(), DeviceKind::Keyboard);
        assert_eq!(device.maybe_name().map(DeviceName::text), Some("Wooting"));
        let physical_path_text = device.maybe_physical_path().map(PhysicalPath::to_string);
        assert_eq!(physical_path_text, Some(String::from("usb/input0")));
    }
}

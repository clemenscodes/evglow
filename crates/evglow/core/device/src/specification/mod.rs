use crate::Device;
use crate::kind::DeviceKind;
use crate::physical_path::PhysicalPath;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HardwareKeyboardSpecification;

impl Layer for HardwareKeyboardSpecification {
    type Layer = DomainLayer;
}

impl Specification<Device> for HardwareKeyboardSpecification {
    fn decide_acceptance(&self, device: &Device) -> CandidateDecision {
        let hardware = device
            .maybe_physical_path()
            .is_some_and(PhysicalPath::is_hardware);
        let keyboard = device.device_kind() == DeviceKind::Keyboard;
        CandidateDecision::from(hardware && keyboard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path::DevicePath;
    use alloc::string::String;
    use fixture::device_factory;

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
    fn only_a_keyboard_of_hardware_is_accepted() {
        let device = device_factory("/dev/input/event3", "Wooting", "usb/input0");
        let next_device = device_factory("/dev/input/event4", "xremap", "py-evdev-uinput");
        let path = DevicePath::from(String::from("/dev/input/event5"));
        let physical_path = PhysicalPath::from(String::from("usb/input1"));
        let peripheral = Device::from((
            path.clone(),
            DeviceKind::Peripheral,
            None,
            Some(physical_path),
        ));
        let keyboard = Device::from((path, DeviceKind::Keyboard, None, None));

        let outcomes = [device, next_device, peripheral, keyboard]
            .map(|device| HardwareKeyboardSpecification.decide_acceptance(&device));

        let expectation = [
            CandidateDecision::Acceptance,
            CandidateDecision::Rejection,
            CandidateDecision::Rejection,
            CandidateDecision::Rejection,
        ];
        assert_eq!(outcomes, expectation);
    }
}

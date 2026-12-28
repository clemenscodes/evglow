use crate::Device;
use crate::choice::DeviceChoice;
use crate::fragment::NameFragment;
use crate::path::DevicePath;
use crate::specification::HardwareKeyboardSpecification;
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct DeviceSelection {
    device_paths: Vec<DevicePath>,
    name_fragments: Vec<NameFragment>,
}

impl Layer for DeviceSelection {
    type Layer = DomainLayer;
}

impl ValueObject for DeviceSelection {}

impl DeviceSelection {
    pub fn choose_devices(&self, devices: &[Device]) -> DeviceChoice {
        let Self {
            device_paths,
            name_fragments,
        } = self;
        let choice = DeviceChoice::default();
        if device_paths.is_empty() && name_fragments.is_empty() {
            return Self::choose_candidates(choice, devices, &HardwareKeyboardSpecification);
        }
        let path_choice = device_paths.iter().fold(choice, DeviceChoice::insert_path);
        name_fragments
            .iter()
            .fold(path_choice, |choice, name_fragment| {
                Self::choose_fragment(choice, devices, name_fragment)
            })
    }

    fn choose_fragment(
        choice: DeviceChoice,
        devices: &[Device],
        name_fragment: &NameFragment,
    ) -> DeviceChoice {
        let absence = devices
            .iter()
            .all(|device| name_fragment.decide_acceptance(device) == CandidateDecision::Rejection);
        if absence {
            return choice.insert_absent_fragment(name_fragment);
        }
        Self::choose_candidates(choice, devices, name_fragment)
    }

    fn choose_candidates<SpecificationType: Specification<Device>>(
        choice: DeviceChoice,
        devices: &[Device],
        specification: &SpecificationType,
    ) -> DeviceChoice {
        devices
            .iter()
            .filter(|device| {
                specification.decide_acceptance(device) == CandidateDecision::Acceptance
            })
            .map(Entity::identity)
            .fold(choice, DeviceChoice::insert_path)
    }
}

impl From<(Vec<DevicePath>, Vec<NameFragment>)> for DeviceSelection {
    fn from((device_paths, name_fragments): (Vec<DevicePath>, Vec<NameFragment>)) -> Self {
        Self {
            device_paths,
            name_fragments,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    mod fixture {
        use super::*;
        use crate::kind::DeviceKind;
        use crate::name::DeviceName;
        use crate::physical_path::PhysicalPath;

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

        pub fn devices_factory() -> [Device; 3] {
            [
                device_factory("/dev/input/event3", "Wooting 60HE", "usb/input0"),
                device_factory("/dev/input/event4", "xremap", "py-evdev-uinput"),
                device_factory("/dev/input/event5", "Moonlander", "usb/input1"),
            ]
        }

        pub fn path_factory(text: &str) -> DevicePath {
            DevicePath::from(String::from(text))
        }
    }

    #[test]
    fn an_empty_selection_chooses_every_keyboard_of_hardware() {
        let devices = fixture::devices_factory();

        let choice = DeviceSelection::default().choose_devices(&devices);

        let expectation = ["/dev/input/event3", "/dev/input/event5"].map(fixture::path_factory);
        assert_eq!(choice.device_paths(), expectation);
        assert_eq!(choice.absent_fragments(), []);
    }

    #[test]
    fn a_selection_chooses_its_paths_and_the_devices_of_its_fragments_once() {
        let devices = fixture::devices_factory();
        let device_paths = ["/dev/input/by-id/keyboard", "/dev/input/event4"]
            .map(fixture::path_factory)
            .to_vec();
        let name_fragments = ["XREMAP", "moon", "razer"]
            .map(|text| NameFragment::from(String::from(text)))
            .to_vec();
        let absent_fragment = NameFragment::from(String::from("razer"));

        let selection = DeviceSelection::from((device_paths, name_fragments));
        let choice = selection.choose_devices(&devices);

        let expectation = [
            "/dev/input/by-id/keyboard",
            "/dev/input/event4",
            "/dev/input/event5",
        ]
        .map(fixture::path_factory);
        assert_eq!(choice.device_paths(), expectation);
        assert_eq!(choice.absent_fragments(), [absent_fragment]);
    }
}

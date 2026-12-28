use crate::Device;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NameFragment {
    text: String,
}

impl Layer for NameFragment {
    type Layer = DomainLayer;
}

impl ValueObject for NameFragment {}

impl NameFragment {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl Specification<Device> for NameFragment {
    fn decide_acceptance(&self, device: &Device) -> CandidateDecision {
        let fragment = self.text.to_lowercase();
        let acceptance = device
            .maybe_name()
            .is_some_and(|name| name.text().to_lowercase().contains(&fragment));
        CandidateDecision::from(acceptance)
    }
}

impl From<String> for NameFragment {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for NameFragment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kind::DeviceKind;
    use crate::name::DeviceName;
    use crate::path::DevicePath;
    use alloc::string::ToString;

    #[test]
    fn a_fragment_accepts_a_name_that_contains_it_in_any_case() {
        let device_path = DevicePath::from(String::from("/dev/input/event4"));
        let maybe_name = Some(DeviceName::from(String::from("XRemap pid=7")));
        let device = Device::from((device_path, DeviceKind::Keyboard, maybe_name, None));
        let fragments = ["xremap", "REMAP", "wooting"];

        let outcomes = fragments
            .map(|text| NameFragment::from(String::from(text)).decide_acceptance(&device));

        let expectation = [
            CandidateDecision::Acceptance,
            CandidateDecision::Acceptance,
            CandidateDecision::Rejection,
        ];
        assert_eq!(outcomes, expectation);
    }

    #[test]
    fn a_fragment_reads_as_its_text() {
        let name_fragment = NameFragment::from(String::from("xremap"));

        let text = name_fragment.to_string();

        assert_eq!(text, "xremap");
        assert_eq!(name_fragment.text(), text);
    }
}

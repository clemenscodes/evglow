use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PhysicalPath {
    text: String,
}

impl Layer for PhysicalPath {
    type Layer = DomainLayer;
}

impl ValueObject for PhysicalPath {}

impl PhysicalPath {
    const SOFTWARE_TEXT: &'static str = "uinput";

    pub fn is_hardware(&self) -> bool {
        !self.text.is_empty() && !self.text.contains(Self::SOFTWARE_TEXT)
    }
}

impl From<String> for PhysicalPath {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for PhysicalPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn only_a_path_of_a_port_is_hardware() {
        let texts = ["usb-0000:0b:00.3-4/input0", "py-evdev-uinput", ""];

        let physical_paths = texts.map(|text| PhysicalPath::from(String::from(text)));

        let outcomes = physical_paths.each_ref().map(PhysicalPath::is_hardware);
        assert_eq!(outcomes, [true, false, false]);
        assert_eq!(physical_paths.map(|path| path.to_string()), texts);
    }
}

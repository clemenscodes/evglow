use crate::fragment::NameFragment;
use crate::path::DevicePath;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct DeviceChoice {
    device_paths: Vec<DevicePath>,
    absent_fragments: Vec<NameFragment>,
}

impl Layer for DeviceChoice {
    type Layer = DomainLayer;
}

impl ValueObject for DeviceChoice {}

impl DeviceChoice {
    pub fn device_paths(&self) -> &[DevicePath] {
        &self.device_paths
    }

    pub fn absent_fragments(&self) -> &[NameFragment] {
        &self.absent_fragments
    }

    pub(crate) fn insert_path(self, device_path: &DevicePath) -> Self {
        let Self {
            mut device_paths,
            absent_fragments,
        } = self;
        if !device_paths.contains(device_path) {
            device_paths.push(device_path.clone());
        }
        Self {
            device_paths,
            absent_fragments,
        }
    }

    pub(crate) fn insert_absent_fragment(self, name_fragment: &NameFragment) -> Self {
        let Self {
            device_paths,
            mut absent_fragments,
        } = self;
        absent_fragments.push(name_fragment.clone());
        Self {
            device_paths,
            absent_fragments,
        }
    }
}

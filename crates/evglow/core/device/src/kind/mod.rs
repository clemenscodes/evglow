use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum DeviceKind {
    Keyboard,
    Peripheral,
}

impl Layer for DeviceKind {
    type Layer = DomainLayer;
}

impl ValueObject for DeviceKind {}

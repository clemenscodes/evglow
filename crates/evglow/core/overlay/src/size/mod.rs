use crate::magnitude::Magnitude;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Size {
    Scale { magnitude: Magnitude },
    Height { magnitude: Magnitude },
}

impl Layer for Size {
    type Layer = DomainLayer;
}

impl ValueObject for Size {}

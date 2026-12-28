use crate::decimal::Decimal;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Position {
    x_axis: Decimal,
    y_axis: Decimal,
}

impl Layer for Position {
    type Layer = DomainLayer;
}

impl ValueObject for Position {}

impl Position {
    pub fn x_axis(&self) -> Decimal {
        self.x_axis
    }

    pub fn y_axis(&self) -> Decimal {
        self.y_axis
    }
}

impl From<(Decimal, Decimal)> for Position {
    fn from((x_axis, y_axis): (Decimal, Decimal)) -> Self {
        Self { x_axis, y_axis }
    }
}

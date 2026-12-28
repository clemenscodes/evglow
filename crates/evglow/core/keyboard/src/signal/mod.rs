use crate::visibility::Visibility;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use evglow_core_key::stroke::KeyStroke;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyboardSignal {
    Stroke { key_stroke: KeyStroke },
    Visibility { visibility: Visibility },
}

impl Layer for KeyboardSignal {
    type Layer = DomainLayer;
}

impl ValueObject for KeyboardSignal {}

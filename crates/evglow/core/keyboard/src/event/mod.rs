use domain_driven_design_application::domain::DomainEvent;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use evglow_core_key::Key;
use evglow_core_key::set::KeySet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyboardEvent {
    Snapshot { key_set: KeySet },
    Press { key: Key },
    Release { key: Key },
    Privacy,
}

impl Layer for KeyboardEvent {
    type Layer = DomainLayer;
}

impl DomainEvent for KeyboardEvent {}

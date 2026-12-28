use crate::Keyboard;
use crate::event::KeyboardEvent;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyboardChange {
    keyboard: Keyboard,
    maybe_event: Option<KeyboardEvent>,
}

impl Layer for KeyboardChange {
    type Layer = DomainLayer;
}

impl ValueObject for KeyboardChange {}

impl KeyboardChange {
    pub fn keyboard(&self) -> &Keyboard {
        &self.keyboard
    }

    pub fn maybe_event(&self) -> Option<&KeyboardEvent> {
        self.maybe_event.as_ref()
    }
}

impl From<Keyboard> for KeyboardChange {
    fn from(keyboard: Keyboard) -> Self {
        let maybe_event = None;
        Self {
            keyboard,
            maybe_event,
        }
    }
}

impl From<(Keyboard, KeyboardEvent)> for KeyboardChange {
    fn from((keyboard, event): (Keyboard, KeyboardEvent)) -> Self {
        let maybe_event = Some(event);
        Self {
            keyboard,
            maybe_event,
        }
    }
}

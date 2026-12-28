use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_keyboard::event::KeyboardEvent;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ViewerEvent {
    Snapshot { key_names: Vec<String> },
    Press { key_name: String },
    Release { key_name: String },
    Privacy,
}

impl Layer for ViewerEvent {
    type Layer = ApplicationLayer;
}

impl From<KeyboardEvent> for ViewerEvent {
    fn from(event: KeyboardEvent) -> Self {
        match event {
            KeyboardEvent::Snapshot { key_set } => {
                let key_names = key_set.into_iter().map(|key| key.to_string()).collect();
                Self::Snapshot { key_names }
            }
            KeyboardEvent::Press { key } => {
                let key_name = key.to_string();
                Self::Press { key_name }
            }
            KeyboardEvent::Release { key } => {
                let key_name = key.to_string();
                Self::Release { key_name }
            }
            KeyboardEvent::Privacy => Self::Privacy,
        }
    }
}

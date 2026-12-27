use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evglow_core_key::Key;
use evglow_core_keyboard::event::KeyboardEvent;
use serde::Serialize;
use serde_json::json;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(crate) enum EventDocument {
    Snapshot { keys: Vec<String> },
    Press { key: String },
    Release { key: String },
    Privacy,
}

impl Layer for EventDocument {
    type Layer = InfrastructureLayer;
}

impl From<KeyboardEvent> for EventDocument {
    fn from(event: KeyboardEvent) -> Self {
        match event {
            KeyboardEvent::Snapshot { key_set } => {
                let keys = key_set.into_iter().map(|key| key.to_string()).collect();
                Self::Snapshot { keys }
            }
            KeyboardEvent::Press { key } => {
                let key = Key::to_string(&key);
                Self::Press { key }
            }
            KeyboardEvent::Release { key } => {
                let key = Key::to_string(&key);
                Self::Release { key }
            }
            KeyboardEvent::Privacy => Self::Privacy,
        }
    }
}

impl fmt::Display for EventDocument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", json!(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_core_key::set::KeySet;
    use evglow_core_key::tests::fixture::key_factory;

    #[test]
    fn every_event_is_a_document_with_its_type() {
        let key = key_factory("KEY_A");
        let key_set = KeySet::from_iter([key.clone()]);
        let events = [
            KeyboardEvent::Snapshot { key_set },
            KeyboardEvent::Press { key: key.clone() },
            KeyboardEvent::Release { key },
            KeyboardEvent::Privacy,
        ];

        let texts = events.map(|event| EventDocument::from(event).to_string());

        let expectation = [
            r#"{"keys":["KEY_A"],"type":"snapshot"}"#,
            r#"{"key":"KEY_A","type":"press"}"#,
            r#"{"key":"KEY_A","type":"release"}"#,
            r#"{"type":"privacy"}"#,
        ];
        assert_eq!(texts, expectation);
    }
}

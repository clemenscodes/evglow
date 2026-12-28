use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::keyboard_channel::event::ViewerEvent;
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

impl From<ViewerEvent> for EventDocument {
    fn from(event: ViewerEvent) -> Self {
        match event {
            ViewerEvent::Snapshot { key_names } => Self::Snapshot { keys: key_names },
            ViewerEvent::Press { key_name } => Self::Press { key: key_name },
            ViewerEvent::Release { key_name } => Self::Release { key: key_name },
            ViewerEvent::Privacy => Self::Privacy,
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

    #[test]
    fn every_event_is_a_document_with_its_type() {
        let key_name = String::from("KEY_A");
        let events = [
            ViewerEvent::Snapshot {
                key_names: vec![key_name.clone()],
            },
            ViewerEvent::Press {
                key_name: key_name.clone(),
            },
            ViewerEvent::Release { key_name },
            ViewerEvent::Privacy,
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

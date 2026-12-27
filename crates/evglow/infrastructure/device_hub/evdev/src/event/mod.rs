use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evdev::{EventSummary, InputEvent};
use evglow_core_key::Key;
use evglow_core_key::motion::KeyMotion;
use evglow_core_key::stroke::KeyStroke;

#[derive(Clone, Debug, Copy)]
pub(crate) struct DeviceEvent {
    event: InputEvent,
}

impl Layer for DeviceEvent {
    type Layer = InfrastructureLayer;
}

impl DeviceEvent {
    pub(crate) fn maybe_key_stroke(&self) -> Option<KeyStroke> {
        match self.event.destructure() {
            EventSummary::Key(_, code, value) => Self::maybe_key_motion(value).map(|key_motion| {
                let key = Key::from(format!("{code:?}"));
                KeyStroke::from((key, key_motion))
            }),
            _ => None,
        }
    }

    fn maybe_key_motion(value: i32) -> Option<KeyMotion> {
        match value {
            0 => Some(KeyMotion::Release),
            1 => Some(KeyMotion::Press),
            _ => None,
        }
    }
}

impl From<InputEvent> for DeviceEvent {
    fn from(event: InputEvent) -> Self {
        Self { event }
    }
}

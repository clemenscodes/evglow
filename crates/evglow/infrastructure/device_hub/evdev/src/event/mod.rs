use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evdev::{EventSummary, InputEvent};
use evglow_application::port::device_hub::stroke::StrokeRecord;

#[derive(Clone, Debug, Copy)]
pub(crate) struct DeviceEvent {
    event: InputEvent,
}

impl Layer for DeviceEvent {
    type Layer = InfrastructureLayer;
}

impl DeviceEvent {
    pub(crate) fn maybe_stroke(&self) -> Option<StrokeRecord> {
        match self.event.destructure() {
            EventSummary::Key(_, code, value) => {
                let key_name = format!("{code:?}");
                Self::compose_stroke(key_name, value)
            }
            _ => None,
        }
    }

    fn compose_stroke(key_name: String, value: i32) -> Option<StrokeRecord> {
        match value {
            0 => Some(StrokeRecord::Release { key_name }),
            1 => Some(StrokeRecord::Press { key_name }),
            _ => None,
        }
    }
}

impl From<InputEvent> for DeviceEvent {
    fn from(event: InputEvent) -> Self {
        Self { event }
    }
}

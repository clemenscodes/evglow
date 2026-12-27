use crate::error::DeviceHubError;
use crate::event::DeviceEvent;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evdev::EventStream;
use evglow_application::port::device_hub;
use evglow_core_key::stroke::KeyStroke;

pub struct StrokeStream {
    device_name: String,
    event_stream: EventStream,
}

impl Layer for StrokeStream {
    type Layer = InfrastructureLayer;
}

impl StrokeStream {
    const ABSENT_NAME: &'static str = "<unknown>";
}

impl device_hub::StrokeStream for StrokeStream {
    type StrokeStreamError = DeviceHubError;

    fn device_name(&self) -> &str {
        &self.device_name
    }

    async fn try_read_stroke(&mut self) -> Result<KeyStroke, Self::StrokeStreamError> {
        loop {
            let event = self.event_stream.next_event().await?;
            if let Some(key_stroke) = DeviceEvent::from(event).maybe_key_stroke() {
                return Ok(key_stroke);
            }
        }
    }
}

impl From<EventStream> for StrokeStream {
    fn from(event_stream: EventStream) -> Self {
        let device_name = event_stream
            .device()
            .name()
            .unwrap_or(Self::ABSENT_NAME)
            .to_owned();
        Self {
            device_name,
            event_stream,
        }
    }
}

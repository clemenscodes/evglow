use crate::composition::Composition;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

pub struct Adapters<CompositionType: Composition> {
    concurrency: CompositionType::Concurrency,
    device_hub: CompositionType::DeviceHub,
    journal: CompositionType::Journal,
    keyboard_channel: CompositionType::KeyboardChannel,
    pause: CompositionType::Pause,
    request_listener: CompositionType::RequestListener,
    window_focus: CompositionType::WindowFocus,
}

impl<CompositionType: Composition> Layer for Adapters<CompositionType> {
    type Layer = ApplicationLayer;
}

impl<CompositionType: Composition> Adapters<CompositionType> {
    pub(crate) fn concurrency(&self) -> &CompositionType::Concurrency {
        &self.concurrency
    }

    pub(crate) fn device_hub(&self) -> &CompositionType::DeviceHub {
        &self.device_hub
    }

    pub(crate) fn journal(&self) -> &CompositionType::Journal {
        &self.journal
    }

    pub(crate) fn keyboard_channel(&self) -> &CompositionType::KeyboardChannel {
        &self.keyboard_channel
    }

    pub(crate) fn pause(&self) -> &CompositionType::Pause {
        &self.pause
    }

    pub(crate) fn request_listener(&self) -> &CompositionType::RequestListener {
        &self.request_listener
    }

    pub(crate) fn window_focus(&self) -> &CompositionType::WindowFocus {
        &self.window_focus
    }
}

impl<CompositionType: Composition>
    From<(
        CompositionType::Concurrency,
        CompositionType::DeviceHub,
        CompositionType::Journal,
        CompositionType::KeyboardChannel,
        CompositionType::Pause,
        CompositionType::RequestListener,
        CompositionType::WindowFocus,
    )> for Adapters<CompositionType>
{
    fn from(
        (concurrency, device_hub, journal, keyboard_channel, pause, request_listener, window_focus): (
            CompositionType::Concurrency,
            CompositionType::DeviceHub,
            CompositionType::Journal,
            CompositionType::KeyboardChannel,
            CompositionType::Pause,
            CompositionType::RequestListener,
            CompositionType::WindowFocus,
        ),
    ) -> Self {
        Self {
            concurrency,
            device_hub,
            journal,
            keyboard_channel,
            pause,
            request_listener,
            window_focus,
        }
    }
}

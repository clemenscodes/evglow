use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evglow_core_keyboard::event::KeyboardEvent;
use evglow_core_keyboard::signal::KeyboardSignal;
use tokio::sync::{broadcast, oneshot};

#[derive(Debug)]
pub(crate) enum ChannelRequest {
    Signal {
        signal: KeyboardSignal,
    },
    Subscription {
        response_sender: oneshot::Sender<(KeyboardEvent, broadcast::Receiver<KeyboardEvent>)>,
    },
}

impl Layer for ChannelRequest {
    type Layer = InfrastructureLayer;
}

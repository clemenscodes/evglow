use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::keyboard_channel::event::ViewerEvent;
use evglow_application::port::keyboard_channel::signal::ChannelSignal;
use tokio::sync::{broadcast, oneshot};

#[derive(Debug)]
pub(crate) enum ChannelRequest {
    Signal {
        signal: ChannelSignal,
    },
    Subscription {
        response_sender: oneshot::Sender<(ViewerEvent, broadcast::Receiver<ViewerEvent>)>,
    },
}

impl Layer for ChannelRequest {
    type Layer = InfrastructureLayer;
}

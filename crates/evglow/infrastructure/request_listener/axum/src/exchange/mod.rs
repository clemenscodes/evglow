mod error;

pub(crate) use error::ExchangeError;

use crate::document::event::EventDocument;
use axum::extract::ws::{Message, WebSocket};
use core::convert::Infallible;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::keyboard_channel::{KeyboardChannel, Subscription};

#[derive(Debug)]
pub(crate) struct EventExchange {
    socket: WebSocket,
}

impl Layer for EventExchange {
    type Layer = InfrastructureLayer;
}

impl EventExchange {
    pub(crate) async fn try_send_events<ChannelType: KeyboardChannel>(
        self,
        keyboard_channel: &ChannelType,
    ) -> Result<Infallible, ExchangeError<ChannelType::KeyboardChannelError>> {
        let Self { mut socket } = self;
        let mut subscription = keyboard_channel
            .try_open_subscription()
            .await
            .map_err(|error| ExchangeError::Channel { error })?;
        loop {
            let event = subscription
                .try_read_event()
                .await
                .map_err(|error| ExchangeError::Channel { error })?;
            let text = EventDocument::from(event).to_string();
            let message = Message::from(text);
            socket
                .send(message)
                .await
                .map_err(|error| ExchangeError::Socket { error })?;
        }
    }
}

impl From<WebSocket> for EventExchange {
    fn from(socket: WebSocket) -> Self {
        Self { socket }
    }
}

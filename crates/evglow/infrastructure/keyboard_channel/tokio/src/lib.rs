mod error;
mod request;
mod subscription;

pub use error::KeyboardChannelError;
pub use subscription::Subscription;

use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use evglow_application::port::keyboard_channel;
use evglow_core_keyboard::Keyboard;
use evglow_core_keyboard::event::KeyboardEvent;
use evglow_core_keyboard::signal::KeyboardSignal;
use request::ChannelRequest;
use tokio::runtime::Handle;
use tokio::sync::{broadcast, mpsc, oneshot};

#[derive(Clone, Debug)]
pub struct KeyboardChannel {
    request_sender: mpsc::Sender<ChannelRequest>,
}

impl Layer for KeyboardChannel {
    type Layer = InfrastructureLayer;
}

impl Adapter for KeyboardChannel {}

impl Port for KeyboardChannel {}

impl DrivenPort for KeyboardChannel {}

impl KeyboardChannel {
    const REQUEST_LIMIT: usize = 512;
    const EVENT_LIMIT: usize = 512;

    async fn serve_requests(mut request_receiver: mpsc::Receiver<ChannelRequest>) {
        let event_sender = broadcast::Sender::new(Self::EVENT_LIMIT);
        let mut keyboard = Keyboard::default();
        while let Some(request) = request_receiver.recv().await {
            keyboard = Self::serve_request(&event_sender, keyboard, request);
        }
    }

    fn serve_request(
        event_sender: &broadcast::Sender<KeyboardEvent>,
        keyboard: Keyboard,
        request: ChannelRequest,
    ) -> Keyboard {
        match request {
            ChannelRequest::Signal { signal } => {
                let change = keyboard.receive_signal(signal);
                if let Some(event) = change.maybe_event() {
                    Self::publish_event(event_sender, event);
                }
                change.keyboard().clone()
            }
            ChannelRequest::Subscription { response_sender } => {
                let snapshot = keyboard.compose_snapshot();
                let event_receiver = event_sender.subscribe();
                match response_sender.send((snapshot, event_receiver)) {
                    Ok(()) | Err(_) => keyboard,
                }
            }
        }
    }

    fn publish_event(event_sender: &broadcast::Sender<KeyboardEvent>, event: &KeyboardEvent) {
        match event_sender.send(event.clone()) {
            Ok(_) | Err(broadcast::error::SendError(_)) => (),
        }
    }
}

impl keyboard_channel::KeyboardChannel for KeyboardChannel {
    type KeyboardChannelError = KeyboardChannelError;
    type Subscription = Subscription;

    async fn try_dispatch_signal(
        &self,
        signal: KeyboardSignal,
    ) -> Result<(), Self::KeyboardChannelError> {
        let request = ChannelRequest::Signal { signal };
        self.request_sender
            .send(request)
            .await
            .map_err(KeyboardChannelError::from)
    }

    async fn try_open_subscription(
        &self,
    ) -> Result<Self::Subscription, Self::KeyboardChannelError> {
        let (response_sender, response_receiver) = oneshot::channel();
        let request = ChannelRequest::Subscription { response_sender };
        self.request_sender.send(request).await?;
        response_receiver
            .await
            .map(|(snapshot, event_receiver)| {
                Subscription::from((self.clone(), snapshot, event_receiver))
            })
            .map_err(KeyboardChannelError::from)
    }
}

impl From<&Handle> for KeyboardChannel {
    fn from(runtime: &Handle) -> Self {
        let (request_sender, request_receiver) = mpsc::channel(Self::REQUEST_LIMIT);
        runtime.spawn(Self::serve_requests(request_receiver));
        Self { request_sender }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::keyboard_channel::{KeyboardChannel as _, Subscription as _};
    use evglow_core_key::motion::KeyMotion;
    use evglow_core_key::set::KeySet;
    use evglow_core_key::stroke::tests::fixture::key_stroke_factory;
    use evglow_core_key::tests::fixture::key_factory;
    use evglow_core_keyboard::visibility::Visibility;
    use fixture::signal_factory;
    use tokio::runtime::Builder;

    mod fixture {
        use super::*;

        pub fn signal_factory(name: &str) -> KeyboardSignal {
            let key_stroke = key_stroke_factory(name, KeyMotion::Press);
            KeyboardSignal::Stroke { key_stroke }
        }
    }

    #[test]
    fn a_subscription_starts_with_the_snapshot_and_receives_every_event() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let keyboard_channel = KeyboardChannel::from(runtime.handle());

        let events = runtime.block_on(async {
            let signal = signal_factory("KEY_A");
            keyboard_channel.try_dispatch_signal(signal).await.unwrap();
            let mut subscription = keyboard_channel.try_open_subscription().await.unwrap();
            let snapshot = subscription.try_read_event().await.unwrap();
            let visibility = Visibility::Privacy;
            let privacy = KeyboardSignal::Visibility { visibility };
            for signal in [signal_factory("KEY_B"), privacy, signal_factory("KEY_C")] {
                keyboard_channel.try_dispatch_signal(signal).await.unwrap();
            }
            let press = subscription.try_read_event().await.unwrap();
            let privacy = subscription.try_read_event().await.unwrap();
            [snapshot, press, privacy]
        });

        let key_set = KeySet::from_iter([key_factory("KEY_A")]);
        let key = key_factory("KEY_B");
        let expectation = [
            KeyboardEvent::Snapshot { key_set },
            KeyboardEvent::Press { key },
            KeyboardEvent::Privacy,
        ];
        assert_eq!(events, expectation);
    }

    #[test]
    fn the_actor_ends_with_the_last_channel() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let (request_sender, request_receiver) = mpsc::channel(1);
        let signal = signal_factory("KEY_A");
        let request = ChannelRequest::Signal { signal };
        let outcome = request_sender.try_send(request);
        drop(request_sender);

        runtime.block_on(KeyboardChannel::serve_requests(request_receiver));

        assert!(outcome.is_ok());
    }

    #[test]
    fn a_channel_whose_actor_is_gone_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let (request_sender, request_receiver) = mpsc::channel(1);
        drop(request_receiver);
        let keyboard_channel = KeyboardChannel { request_sender };

        let dispatch = keyboard_channel.try_dispatch_signal(signal_factory("KEY_A"));
        let dispatch_outcome = runtime.block_on(dispatch);
        let subscription_outcome = runtime.block_on(keyboard_channel.try_open_subscription());

        let error = KeyboardChannelError::Closure;
        assert_eq!(dispatch_outcome, Err(error));
        assert_eq!(subscription_outcome.unwrap_err(), error);
    }
}

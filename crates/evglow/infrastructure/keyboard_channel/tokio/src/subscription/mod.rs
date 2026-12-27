use crate::KeyboardChannel;
use crate::error::KeyboardChannelError;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evglow_application::port::keyboard_channel;
use evglow_application::port::keyboard_channel::KeyboardChannel as _;
use evglow_core_keyboard::event::KeyboardEvent;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

#[derive(Debug)]
pub struct Subscription {
    keyboard_channel: KeyboardChannel,
    maybe_snapshot: Option<KeyboardEvent>,
    event_receiver: broadcast::Receiver<KeyboardEvent>,
}

impl Layer for Subscription {
    type Layer = InfrastructureLayer;
}

impl keyboard_channel::Subscription for Subscription {
    type SubscriptionError = KeyboardChannelError;

    async fn try_read_event(&mut self) -> Result<KeyboardEvent, Self::SubscriptionError> {
        loop {
            if let Some(snapshot) = self.maybe_snapshot.take() {
                return Ok(snapshot);
            }
            match self.event_receiver.recv().await {
                Ok(event) => return Ok(event),
                Err(RecvError::Closed) => return Err(KeyboardChannelError::Closure),
                Err(RecvError::Lagged(_)) => {
                    *self = self.keyboard_channel.try_open_subscription().await?;
                }
            }
        }
    }
}

impl
    From<(
        KeyboardChannel,
        KeyboardEvent,
        broadcast::Receiver<KeyboardEvent>,
    )> for Subscription
{
    fn from(
        (keyboard_channel, snapshot, event_receiver): (
            KeyboardChannel,
            KeyboardEvent,
            broadcast::Receiver<KeyboardEvent>,
        ),
    ) -> Self {
        let maybe_snapshot = Some(snapshot);
        Self {
            keyboard_channel,
            maybe_snapshot,
            event_receiver,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::keyboard_channel::Subscription as _;
    use fixture::signal_factory;
    use tokio::runtime::Builder;
    use tokio::sync::mpsc;

    mod fixture {
        use evglow_core_key::motion::KeyMotion;
        use evglow_core_key::stroke::tests::fixture::key_stroke_factory;
        use evglow_core_keyboard::signal::KeyboardSignal;

        pub fn signal_factory(name: &str) -> KeyboardSignal {
            let key_stroke = key_stroke_factory(name, KeyMotion::Press);
            KeyboardSignal::Stroke { key_stroke }
        }
    }

    #[test]
    fn a_subscription_that_lags_starts_again_with_the_snapshot() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let keyboard_channel = KeyboardChannel::from(runtime.handle());

        let events = runtime.block_on(async {
            let mut subscription = keyboard_channel.try_open_subscription().await.unwrap();
            let first_snapshot = subscription.try_read_event().await.unwrap();
            for _ in 0..=KeyboardChannel::EVENT_LIMIT {
                let signal = signal_factory("KEY_A");
                keyboard_channel.try_dispatch_signal(signal).await.unwrap();
            }
            let next_subscription = keyboard_channel.try_open_subscription().await.unwrap();
            let next_snapshot = subscription.try_read_event().await.unwrap();
            [
                first_snapshot,
                next_snapshot,
                next_subscription.maybe_snapshot.unwrap(),
            ]
        });

        assert_ne!(events[0], events[1]);
        assert_eq!(events[1], events[2]);
    }

    #[test]
    fn a_subscription_without_its_channel_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let (request_sender, request_receiver) = mpsc::channel(1);
        drop(request_receiver);
        let keyboard_channel = KeyboardChannel { request_sender };
        let (event_sender, event_receiver) = broadcast::channel(1);
        let mut subscription = Subscription {
            keyboard_channel,
            maybe_snapshot: None,
            event_receiver,
        };
        for _ in 0..2 {
            event_sender.send(KeyboardEvent::Privacy).unwrap();
        }
        drop(event_sender);

        let first_outcome = runtime.block_on(subscription.try_read_event());
        let event_outcome = runtime.block_on(subscription.try_read_event());
        let closure_outcome = runtime.block_on(subscription.try_read_event());

        assert_eq!(first_outcome, Err(KeyboardChannelError::Closure));
        assert_eq!(event_outcome, Ok(KeyboardEvent::Privacy));
        assert_eq!(closure_outcome, Err(KeyboardChannelError::Closure));
    }
}

use crate::KeyboardChannel;
use crate::error::KeyboardChannelError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::keyboard_channel;
use evglow_application::port::keyboard_channel::KeyboardChannel as _;
use evglow_application::port::keyboard_channel::event::ViewerEvent;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

#[derive(Debug)]
pub struct Subscription {
    keyboard_channel: KeyboardChannel,
    maybe_snapshot: Option<ViewerEvent>,
    event_receiver: broadcast::Receiver<ViewerEvent>,
}

impl Layer for Subscription {
    type Layer = InfrastructureLayer;
}

impl keyboard_channel::Subscription for Subscription {
    type SubscriptionError = KeyboardChannelError;

    async fn try_read_event(&mut self) -> Result<ViewerEvent, Self::SubscriptionError> {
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
        ViewerEvent,
        broadcast::Receiver<ViewerEvent>,
    )> for Subscription
{
    fn from(
        (keyboard_channel, snapshot, event_receiver): (
            KeyboardChannel,
            ViewerEvent,
            broadcast::Receiver<ViewerEvent>,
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
        use evglow_application::port::device_hub::stroke::StrokeRecord;
        use evglow_application::port::keyboard_channel::signal::ChannelSignal;

        pub fn signal_factory(name: &str) -> ChannelSignal {
            let key_name = String::from(name);
            let stroke_record = StrokeRecord::Press { key_name };
            ChannelSignal::Stroke { stroke_record }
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
            event_sender.send(ViewerEvent::Privacy).unwrap();
        }
        drop(event_sender);

        let first_outcome = runtime.block_on(subscription.try_read_event());
        let event_outcome = runtime.block_on(subscription.try_read_event());
        let closure_outcome = runtime.block_on(subscription.try_read_event());

        assert_eq!(first_outcome, Err(KeyboardChannelError::Closure));
        assert_eq!(event_outcome, Ok(ViewerEvent::Privacy));
        assert_eq!(closure_outcome, Err(KeyboardChannelError::Closure));
    }
}

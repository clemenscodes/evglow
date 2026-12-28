pub mod event;
pub mod signal;
pub mod state;

use core::error::Error;
use domain_driven_design_application::port::DrivenPort;
use event::ViewerEvent;
use signal::ChannelSignal;

pub trait Subscription: Send {
    type SubscriptionError: Error + Send + Sync + 'static;

    fn try_read_event(
        &mut self,
    ) -> impl Future<Output = Result<ViewerEvent, Self::SubscriptionError>> + Send;
}

pub trait KeyboardChannel: DrivenPort + Send + Sync {
    type KeyboardChannelError: Error + Send + Sync + 'static;
    type Subscription: Subscription<SubscriptionError = Self::KeyboardChannelError>;

    fn try_dispatch_signal(
        &self,
        signal: ChannelSignal,
    ) -> impl Future<Output = Result<(), Self::KeyboardChannelError>> + Send;

    fn try_open_subscription(
        &self,
    ) -> impl Future<Output = Result<Self::Subscription, Self::KeyboardChannelError>> + Send;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::port::keyboard_channel::event::ViewerEvent;
        use crate::port::keyboard_channel::signal::ChannelSignal;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::fmt;
        use std::sync::{Arc, Mutex};

        #[derive(Clone, Debug)]
        pub(crate) struct Subscription;

        impl crate::port::keyboard_channel::Subscription for Subscription {
            type SubscriptionError = fmt::Error;

            async fn try_read_event(&mut self) -> Result<ViewerEvent, Self::SubscriptionError> {
                Err(fmt::Error)
            }
        }

        #[derive(Clone, Debug)]
        pub(crate) struct KeyboardChannel {
            pub(crate) outcome: Result<(), fmt::Error>,
            pub(crate) signals: Arc<Mutex<Vec<ChannelSignal>>>,
        }

        impl Default for KeyboardChannel {
            fn default() -> Self {
                Self {
                    outcome: Ok(()),
                    signals: Arc::default(),
                }
            }
        }

        impl Layer for KeyboardChannel {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for KeyboardChannel {}

        impl Port for KeyboardChannel {}

        impl DrivenPort for KeyboardChannel {}

        impl KeyboardChannel {
            pub(crate) fn signals(&self) -> Vec<ChannelSignal> {
                self.signals.lock().unwrap().clone()
            }
        }

        impl crate::port::keyboard_channel::KeyboardChannel for KeyboardChannel {
            type KeyboardChannelError = fmt::Error;
            type Subscription = Subscription;

            async fn try_dispatch_signal(
                &self,
                signal: ChannelSignal,
            ) -> Result<(), Self::KeyboardChannelError> {
                self.signals.lock().unwrap().push(signal);
                self.outcome
            }

            async fn try_open_subscription(
                &self,
            ) -> Result<Self::Subscription, Self::KeyboardChannelError> {
                Ok(Subscription)
            }
        }
    }
}

use crate::request::ChannelRequest;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use tokio::sync::{mpsc, oneshot};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum KeyboardChannelError {
    Closure,
}

impl Layer for KeyboardChannelError {
    type Layer = InfrastructureLayer;
}

impl From<mpsc::error::SendError<ChannelRequest>> for KeyboardChannelError {
    fn from(_: mpsc::error::SendError<ChannelRequest>) -> Self {
        Self::Closure
    }
}

impl From<oneshot::error::RecvError> for KeyboardChannelError {
    fn from(_: oneshot::error::RecvError) -> Self {
        Self::Closure
    }
}

impl fmt::Display for KeyboardChannelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closure => write!(formatter, "the channel of the keyboard is closed"),
        }
    }
}

impl core::error::Error for KeyboardChannelError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_response_that_never_comes_is_the_closure_of_the_channel() {
        let (response_sender, response_receiver) = oneshot::channel::<()>();
        drop(response_sender);

        let closure_error = response_receiver.blocking_recv().unwrap_err();
        let error = KeyboardChannelError::from(closure_error);

        assert_eq!(error, KeyboardChannelError::Closure);
        assert_eq!(error.to_string(), "the channel of the keyboard is closed");
    }
}

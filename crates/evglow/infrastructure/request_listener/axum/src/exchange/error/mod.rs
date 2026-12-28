use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;

#[derive(Debug)]
pub(crate) enum ExchangeError<ChannelError> {
    Channel { error: ChannelError },
    Socket { error: axum::Error },
}

impl<ChannelError> Layer for ExchangeError<ChannelError> {
    type Layer = InfrastructureLayer;
}

impl<ChannelError: fmt::Display> fmt::Display for ExchangeError<ChannelError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Channel { error } => write!(formatter, "a WebSocket ended: {error}"),
            Self::Socket { error } => write!(formatter, "a WebSocket failed: {error}"),
        }
    }
}

impl<ChannelError: fmt::Debug + fmt::Display> core::error::Error for ExchangeError<ChannelError> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_names_the_side_that_ended() {
        let errors = [
            ExchangeError::Channel { error: "closed" },
            ExchangeError::Socket {
                error: axum::Error::new(fmt::Error),
            },
        ];

        let texts = errors.map(|error| error.to_string());

        assert_eq!(texts[0], "a WebSocket ended: closed");
        assert!(texts[1].starts_with("a WebSocket failed: "));
    }
}

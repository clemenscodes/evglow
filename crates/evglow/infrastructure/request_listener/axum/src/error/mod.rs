use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::net::SocketAddr;

#[derive(Debug)]
pub enum RequestListenerError {
    Socket {
        socket_address: SocketAddr,
        error: io::Error,
    },
    Server {
        error: io::Error,
    },
}

impl From<io::Error> for RequestListenerError {
    fn from(error: io::Error) -> Self {
        Self::Server { error }
    }
}

impl Layer for RequestListenerError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for RequestListenerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Socket {
                socket_address,
                error,
            } => write!(formatter, "cannot listen on {socket_address}: {error}"),
            Self::Server { error } => write!(formatter, "the server of the page ended: {error}"),
        }
    }
}

impl core::error::Error for RequestListenerError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_that_ends_is_an_error() {
        let error = io::Error::from(io::ErrorKind::BrokenPipe);

        let text = RequestListenerError::from(error).to_string();

        assert!(text.starts_with("the server of the page ended: "));
    }
}

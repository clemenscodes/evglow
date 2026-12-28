use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum HyprlandError {
    Socket { error: io::Error },
    Document { error: serde_json::Error },
    Closure,
}

impl Layer for HyprlandError {
    type Layer = InfrastructureLayer;
}

impl From<io::Error> for HyprlandError {
    fn from(error: io::Error) -> Self {
        Self::Socket { error }
    }
}

impl From<serde_json::Error> for HyprlandError {
    fn from(error: serde_json::Error) -> Self {
        Self::Document { error }
    }
}

impl fmt::Display for HyprlandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Socket { error } => write!(formatter, "the socket of Hyprland failed: {error}"),
            Self::Document { error } => {
                write!(formatter, "the response of Hyprland is no window: {error}")
            }
            Self::Closure => write!(formatter, "Hyprland closed its socket"),
        }
    }
}

impl core::error::Error for HyprlandError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_states_what_failed() {
        let socket_error = io::Error::from(io::ErrorKind::NotFound);
        let document_error = serde_json::from_str::<bool>("").unwrap_err();
        let errors = [
            HyprlandError::from(socket_error),
            HyprlandError::from(document_error),
            HyprlandError::Closure,
        ];

        let texts = errors.map(|error| error.to_string());

        assert!(texts[0].starts_with("the socket of Hyprland failed: "));
        assert!(texts[1].starts_with("the response of Hyprland is no window: "));
        assert_eq!(texts[2], "Hyprland closed its socket");
    }
}

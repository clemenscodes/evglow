use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum WindowFocusError<ConnectionError> {
    Absence,
    Connection { error: ConnectionError },
}

impl<ConnectionError> Layer for WindowFocusError<ConnectionError> {
    type Layer = ApplicationLayer;
}

impl<ConnectionError: fmt::Display> fmt::Display for WindowFocusError<ConnectionError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absence => write!(formatter, "there is no compositor of windows"),
            Self::Connection { error } => {
                write!(
                    formatter,
                    "the connection to the compositor failed: {error}"
                )
            }
        }
    }
}

impl<ConnectionError: fmt::Debug + fmt::Display> core::error::Error
    for WindowFocusError<ConnectionError>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_states_the_absence_and_the_connection() {
        let connection_error = String::from("the socket is closed");
        let errors = [
            WindowFocusError::Absence,
            WindowFocusError::Connection {
                error: connection_error,
            },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "there is no compositor of windows",
            "the connection to the compositor failed: the socket is closed",
        ];
        assert_eq!(texts, expectation);
    }
}

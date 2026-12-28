use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum BroadcastError<ListenerError> {
    DeviceAbsence,
    Listener { error: ListenerError },
}

impl<ListenerError> Layer for BroadcastError<ListenerError> {
    type Layer = ApplicationLayer;
}

impl<ListenerError: fmt::Display> fmt::Display for BroadcastError<ListenerError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceAbsence => write!(
                formatter,
                "there is no input device to watch, --list-devices lists the available ones. Reading them needs the group input: sudo usermod -aG input $USER, then log out and back in"
            ),
            Self::Listener { error } => write!(formatter, "{error}"),
        }
    }
}

impl<ListenerError: fmt::Debug + fmt::Display> core::error::Error
    for BroadcastError<ListenerError>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_states_the_way_out_or_the_error_of_the_listener() {
        let error = String::from("the port is in use");
        let errors = [
            BroadcastError::DeviceAbsence,
            BroadcastError::Listener { error },
        ];

        let texts = errors.map(|error| error.to_string());

        assert!(texts[0].contains("--list-devices"));
        assert!(texts[0].contains("sudo usermod -aG input $USER"));
        assert_eq!(texts[1], "the port is in use");
    }
}

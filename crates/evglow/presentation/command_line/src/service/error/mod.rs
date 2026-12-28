use domain_driven_design_application::layer::{Layer, PresentationLayer};
use evglow_application::broadcast::BroadcastError;
use evglow_application::setting::overlay::OverlaySettingError;
use evglow_infrastructure_journal_tracing_subscriber::JournalError;
use evglow_infrastructure_pattern_regular_expression::PatternError;
use evglow_infrastructure_request_listener_axum::RequestListenerError;
use evglow_infrastructure_setting_repository_toml::SettingRepositoryError;
use std::fmt;
use std::io;

#[derive(Debug)]
pub(crate) enum ServiceError {
    Setting {
        error: SettingRepositoryError,
    },
    Journal {
        error: JournalError,
    },
    Runtime {
        error: io::Error,
    },
    Pattern {
        error: PatternError,
    },
    Overlay {
        error: OverlaySettingError,
    },
    Broadcast {
        error: BroadcastError<RequestListenerError>,
    },
}

impl Layer for ServiceError {
    type Layer = PresentationLayer;
}

impl From<SettingRepositoryError> for ServiceError {
    fn from(error: SettingRepositoryError) -> Self {
        Self::Setting { error }
    }
}

impl From<JournalError> for ServiceError {
    fn from(error: JournalError) -> Self {
        Self::Journal { error }
    }
}

impl From<io::Error> for ServiceError {
    fn from(error: io::Error) -> Self {
        Self::Runtime { error }
    }
}

impl From<PatternError> for ServiceError {
    fn from(error: PatternError) -> Self {
        Self::Pattern { error }
    }
}

impl From<OverlaySettingError> for ServiceError {
    fn from(error: OverlaySettingError) -> Self {
        Self::Overlay { error }
    }
}

impl From<BroadcastError<RequestListenerError>> for ServiceError {
    fn from(error: BroadcastError<RequestListenerError>) -> Self {
        Self::Broadcast { error }
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setting { error } => write!(formatter, "{error}"),
            Self::Journal { error } => write!(formatter, "{error}"),
            Self::Runtime { error } => write!(formatter, "cannot start the runtime: {error}"),
            Self::Pattern { error } => write!(formatter, "{error}"),
            Self::Overlay { error } => write!(formatter, "{error}"),
            Self::Broadcast { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for ServiceError {}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::setting_repository::SettingRepository as _;
    use evglow_application::setting::overlay::OverlaySetting;
    use evglow_infrastructure_journal_tracing_subscriber::Journal;
    use evglow_infrastructure_pattern_regular_expression::Pattern;
    use evglow_infrastructure_setting_repository_toml::SettingRepository;
    use std::path::Path;

    #[test]
    fn an_error_reads_as_the_error_it_contains() {
        let path = Path::new("/dev/null/evglow");
        let setting_error = SettingRepository.try_read_setting(path).unwrap_err();
        let journal_error = Journal::try_from(Some(path)).unwrap_err();
        let runtime_error = io::Error::from(io::ErrorKind::OutOfMemory);
        let pattern_error = Pattern::try_from("(").unwrap_err();
        let layout_name = Some(String::from("dvorak"));
        let overlay_setting = OverlaySetting::from((layout_name, None, None, None, None));
        let overlay_error = overlay_setting.try_compose_overlay().unwrap_err();
        let errors = [
            ServiceError::from(setting_error),
            ServiceError::from(journal_error),
            ServiceError::from(runtime_error),
            ServiceError::from(pattern_error),
            ServiceError::from(overlay_error),
            ServiceError::from(BroadcastError::DeviceAbsence),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectations = [
            "cannot read the config file ",
            "cannot open the log ",
            "cannot start the runtime: ",
            "invalid regular expression: ",
            "invalid layout: ",
            "there is no input device to watch",
        ];
        for (text, expectation) in texts.iter().zip(expectations) {
            assert!(text.starts_with(expectation), "{text}");
        }
    }
}

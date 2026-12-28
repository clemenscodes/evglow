mod error;

pub use error::JournalError;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::journal;
use evglow_application::port::journal::entry::JournalEntry;
use evglow_application::port::journal::severity::Severity;
use std::fs::{File, OpenOptions, create_dir_all};
use std::io;
use std::path::Path;
use std::sync::Mutex;
use tracing::level_filters::LevelFilter;
use tracing::{Dispatch, dispatcher};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{EnvFilter, fmt, registry};

#[derive(Clone, Debug)]
pub struct Journal {
    dispatch: Dispatch,
}

impl Layer for Journal {
    type Layer = InfrastructureLayer;
}

impl Adapter for Journal {}

impl Port for Journal {}

impl DrivenPort for Journal {}

impl Journal {
    fn try_open_log(path: &Path) -> Result<File, JournalError> {
        path.parent()
            .map_or(Ok(()), create_dir_all)
            .and_then(|()| OpenOptions::new().create(true).append(true).open(path))
            .map_err(|error| {
                let path = path.to_path_buf();
                JournalError::File { path, error }
            })
    }
}

impl journal::Journal for Journal {
    fn write_entry(&self, entry: &JournalEntry<'_>) {
        dispatcher::with_default(&self.dispatch, || match entry.severity() {
            Severity::Information => tracing::info!(target: "evglow", "{entry}"),
            Severity::Caution => tracing::warn!(target: "evglow", "{entry}"),
            Severity::Fault => tracing::error!(target: "evglow", "{entry}"),
        });
    }
}

impl TryFrom<Option<&Path>> for Journal {
    type Error = JournalError;

    fn try_from(maybe_path: Option<&Path>) -> Result<Self, Self::Error> {
        let maybe_file = maybe_path.map(Self::try_open_log).transpose()?;
        let filter = EnvFilter::builder()
            .with_default_directive(LevelFilter::INFO.into())
            .from_env_lossy();
        let error_layer = fmt::layer().with_writer(io::stderr).with_ansi(false);
        let maybe_file_layer = maybe_file.map(|file| {
            let writer = Mutex::new(file);
            fmt::layer().with_writer(writer).with_ansi(false)
        });
        let subscriber = registry()
            .with(filter)
            .with(error_layer)
            .with(maybe_file_layer);
        let dispatch = Dispatch::new(subscriber);
        Ok(Self { dispatch })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::journal::Journal as _;
    use std::env::temp_dir;
    use std::fs::{read_to_string, remove_dir_all};
    use std::process;

    #[test]
    fn every_entry_is_appended_to_the_log_with_its_severity() {
        let parent_path = temp_dir().join(format!("evglow-journal-{}", process::id()));
        let path = parent_path.join("log/evglow.log");
        let error = &core::fmt::Error;

        for _ in 0..2 {
            let journal = Journal::try_from(Some(path.as_path())).unwrap();
            journal.write_entry(&JournalEntry::CompositorAbsence);
            journal.write_entry(&JournalEntry::ChannelError { error });
            let socket_address = ([127, 0, 0, 1], 7331).into();
            journal.write_entry(&JournalEntry::Address { socket_address });
        }

        let text = read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 6);
        assert!(lines[0].contains(" WARN evglow: Hyprland IPC not available"));
        assert!(lines[1].contains(" ERROR evglow: "));
        assert!(lines[5].contains(" INFO evglow: UI on http://127.0.0.1:7331"));
        remove_dir_all(parent_path).unwrap();
    }

    #[test]
    fn a_log_in_a_file_is_an_error() {
        let path = Path::new("/dev/null/evglow.log");

        let error = Journal::try_from(Some(path)).unwrap_err();

        assert!(
            error
                .to_string()
                .starts_with("cannot open the log /dev/null/evglow.log: ")
        );
    }
}

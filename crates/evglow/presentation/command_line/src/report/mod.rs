use crate::arguments::Arguments;
use crate::service::{KeyboardService, ServiceError};
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use evglow_application::listing::DeviceListing;
use evglow_application::port::journal::Journal;
use evglow_application::port::journal::entry::JournalEntry;
use evglow_infrastructure_device_hub_evdev::DeviceHub;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Debug)]
pub(crate) enum Report {
    Listing { listing: DeviceListing },
    Success,
    Failure,
    Error { error: ServiceError },
}

impl Layer for Report {
    type Layer = PresentationLayer;
}

impl Report {
    pub(crate) fn try_write_text<OutputType: Write, ErrorOutputType: Write>(
        &self,
        mut output: OutputType,
        mut error_output: ErrorOutputType,
    ) -> io::Result<ExitCode> {
        match self {
            Self::Listing { listing } => writeln!(output, "{listing}").map(|()| ExitCode::SUCCESS),
            Self::Success => Ok(ExitCode::SUCCESS),
            Self::Failure => Ok(ExitCode::FAILURE),
            Self::Error { error } => {
                writeln!(error_output, "evglow: {error}").map(|()| ExitCode::FAILURE)
            }
        }
    }
}

impl From<Arguments> for Report {
    fn from(arguments: Arguments) -> Self {
        if arguments.is_listing() {
            let device_hub = DeviceHub::from(());
            let listing = DeviceListing::from(&device_hub);
            return Self::Listing { listing };
        }
        match KeyboardService::try_from(arguments) {
            Ok(service) => {
                let outcome = service.try_broadcast_keys();
                Self::from((service.journal(), outcome))
            }
            Err(error) => Self::Error { error },
        }
    }
}

impl<JournalType: Journal> From<(&JournalType, Result<(), ServiceError>)> for Report {
    fn from((journal, outcome): (&JournalType, Result<(), ServiceError>)) -> Self {
        match outcome {
            Ok(()) => Self::Success,
            Err(error) => {
                let entry = JournalEntry::ProgramError { error: &error };
                journal.write_entry(&entry);
                Self::Failure
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use std::env::temp_dir;
    use std::fs::{read_to_string, remove_file};
    use std::process;

    mod fixture {
        use super::*;

        pub fn text_factory(texts: &str) -> (Report, String, String) {
            let arguments = Arguments::parse_from(texts.split(' '));
            let report = Report::from(arguments);
            let mut output = Vec::new();
            let mut error_output = Vec::new();
            report
                .try_write_text(&mut output, &mut error_output)
                .unwrap();
            let text = String::from_utf8(output).unwrap();
            let error_text = String::from_utf8(error_output).unwrap();
            (report, text, error_text)
        }
    }

    #[test]
    fn a_listing_is_written_to_the_output() {
        let texts = "evglow --list-devices";

        let (report, text, error_text) = fixture::text_factory(texts);

        assert!(matches!(report, Report::Listing { .. }));
        assert!(text.starts_with("PATH "));
        assert!(error_text.is_empty());
    }

    #[test]
    fn an_error_before_the_journal_is_written_to_the_error_output() {
        let texts = "evglow --config /absent/evglow.toml";

        let (report, text, error_text) = fixture::text_factory(texts);

        assert!(matches!(report, Report::Error { .. }));
        assert!(text.is_empty());
        assert!(error_text.starts_with("evglow: cannot read the config file "));
    }

    #[test]
    fn an_error_of_the_broadcast_is_written_to_the_log() {
        let path = temp_dir().join(format!("evglow-report-{}.log", process::id()));
        let path_display = path.display();
        let texts = format!("evglow --device-path /dev/null --log {path_display}");

        let (report, text, error_text) = fixture::text_factory(&texts);

        assert!(matches!(report, Report::Failure));
        assert!(text.is_empty());
        assert!(error_text.is_empty());
        let report_text = read_to_string(&path).unwrap();
        assert!(report_text.contains("there is no input device to watch"));
        remove_file(path).unwrap();
    }

    #[test]
    fn a_success_writes_nothing() {
        let journal = evglow_infrastructure_journal_tracing_subscriber::Journal::try_from(None)
            .unwrap();
        let mut output = Vec::new();

        let report = Report::from((&journal, Ok(())));
        let exit_code = report.try_write_text(&mut output, io::empty());

        assert_eq!(exit_code.unwrap(), ExitCode::SUCCESS);
        assert!(output.is_empty());
    }
}

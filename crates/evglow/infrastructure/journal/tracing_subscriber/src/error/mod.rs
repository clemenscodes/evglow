use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum JournalError {
    File { path: PathBuf, error: io::Error },
}

impl Layer for JournalError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for JournalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, error } => {
                let path = path.display();
                write!(formatter, "cannot open the log {path}: {error}")
            }
        }
    }
}

impl core::error::Error for JournalError {}

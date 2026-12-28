use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SettingRepositoryError {
    File {
        path: PathBuf,
        error: io::Error,
    },
    Syntax {
        path: PathBuf,
        error: toml::de::Error,
    },
}

impl Layer for SettingRepositoryError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for SettingRepositoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, error } => {
                let path = path.display();
                write!(formatter, "cannot read the config file {path}: {error}")
            }
            Self::Syntax { path, error } => {
                let path = path.display();
                write!(formatter, "cannot parse the config file {path}: {error}")
            }
        }
    }
}

impl core::error::Error for SettingRepositoryError {}

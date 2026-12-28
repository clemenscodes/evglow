use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum DeviceHubError {
    Device { error: io::Error },
}

impl Layer for DeviceHubError {
    type Layer = InfrastructureLayer;
}

impl From<io::Error> for DeviceHubError {
    fn from(error: io::Error) -> Self {
        Self::Device { error }
    }
}

impl fmt::Display for DeviceHubError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for DeviceHubError {}

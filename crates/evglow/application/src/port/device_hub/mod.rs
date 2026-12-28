pub mod record;
pub mod stroke;

use core::error::Error;
use domain_driven_design_application::port::DrivenPort;
use record::DeviceRecord;
use stroke::StrokeRecord;

pub trait StrokeStream: Send {
    type StrokeStreamError: Error + Send + Sync + 'static;

    fn device_name(&self) -> &str;

    fn try_read_stroke(
        &mut self,
    ) -> impl Future<Output = Result<StrokeRecord, Self::StrokeStreamError>> + Send;
}

pub trait DeviceHub: DrivenPort + Send + Sync {
    type DeviceHubError: Error + Send + Sync + 'static;
    type StrokeStream: StrokeStream;

    fn read_devices(&self) -> impl Iterator<Item = DeviceRecord>;

    fn try_open_device(
        &self,
        device_path: &str,
    ) -> Result<Self::StrokeStream, Self::DeviceHubError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::port::device_hub::record::DeviceRecord;
        use crate::port::device_hub::stroke::StrokeRecord;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::fmt;
        use std::vec;

        #[derive(Clone, Debug)]
        pub(crate) struct StrokeStream {
            device_name: String,
            stroke_records: vec::IntoIter<StrokeRecord>,
        }

        impl crate::port::device_hub::StrokeStream for StrokeStream {
            type StrokeStreamError = fmt::Error;

            fn device_name(&self) -> &str {
                &self.device_name
            }

            async fn try_read_stroke(&mut self) -> Result<StrokeRecord, Self::StrokeStreamError> {
                self.stroke_records.next().ok_or(fmt::Error)
            }
        }

        #[derive(Clone, Debug)]
        pub(crate) struct DeviceHub {
            device_records: Vec<DeviceRecord>,
        }

        impl Layer for DeviceHub {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for DeviceHub {}

        impl Port for DeviceHub {}

        impl DrivenPort for DeviceHub {}

        impl From<Vec<DeviceRecord>> for DeviceHub {
            fn from(device_records: Vec<DeviceRecord>) -> Self {
                Self { device_records }
            }
        }

        impl crate::port::device_hub::DeviceHub for DeviceHub {
            type DeviceHubError = fmt::Error;
            type StrokeStream = StrokeStream;

            fn read_devices(&self) -> impl Iterator<Item = DeviceRecord> {
                self.device_records.iter().cloned()
            }

            fn try_open_device(
                &self,
                device_path: &str,
            ) -> Result<Self::StrokeStream, Self::DeviceHubError> {
                let device_record = self
                    .device_records
                    .iter()
                    .find(|device_record| device_record.device_path() == device_path)
                    .ok_or(fmt::Error)?;
                let device_name = String::from(device_record.maybe_name().unwrap());
                let key_name = String::from("KEY_A");
                let stroke_records = vec![StrokeRecord::Press { key_name }].into_iter();
                Ok(StrokeStream {
                    device_name,
                    stroke_records,
                })
            }
        }
    }
}

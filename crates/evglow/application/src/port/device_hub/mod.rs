use core::error::Error;
use domain_driven_design_core::port::DrivenPort;
use evglow_core_device::Device;
use evglow_core_device::path::DevicePath;
use evglow_core_key::stroke::KeyStroke;

pub trait StrokeStream: Send {
    type StrokeStreamError: Error + Send + Sync + 'static;

    fn device_name(&self) -> &str;

    fn try_read_stroke(
        &mut self,
    ) -> impl Future<Output = Result<KeyStroke, Self::StrokeStreamError>> + Send;
}

pub trait DeviceHub: DrivenPort + Send + Sync {
    type DeviceHubError: Error + Send + Sync + 'static;
    type StrokeStream: StrokeStream;

    fn read_devices(&self) -> impl Iterator<Item = Device>;

    fn try_open_device(
        &self,
        device_path: &DevicePath,
    ) -> Result<Self::StrokeStream, Self::DeviceHubError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::entity::Entity;
        use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_core::port::{DrivenPort, Port};
        use evglow_core_device::Device;
        use evglow_core_device::path::DevicePath;
        use evglow_core_key::motion::KeyMotion;
        use evglow_core_key::stroke::KeyStroke;
        use evglow_core_key::stroke::tests::fixture::key_stroke_factory;
        use std::fmt;
        use std::vec;

        #[derive(Clone, Debug)]
        pub(crate) struct StrokeStream {
            device_name: String,
            key_strokes: vec::IntoIter<KeyStroke>,
        }

        impl crate::port::device_hub::StrokeStream for StrokeStream {
            type StrokeStreamError = fmt::Error;

            fn device_name(&self) -> &str {
                &self.device_name
            }

            async fn try_read_stroke(&mut self) -> Result<KeyStroke, Self::StrokeStreamError> {
                self.key_strokes.next().ok_or(fmt::Error)
            }
        }

        #[derive(Clone, Debug)]
        pub(crate) struct DeviceHub {
            devices: Vec<Device>,
        }

        impl Layer for DeviceHub {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for DeviceHub {}

        impl Port for DeviceHub {}

        impl DrivenPort for DeviceHub {}

        impl From<Vec<Device>> for DeviceHub {
            fn from(devices: Vec<Device>) -> Self {
                Self { devices }
            }
        }

        impl crate::port::device_hub::DeviceHub for DeviceHub {
            type DeviceHubError = fmt::Error;
            type StrokeStream = StrokeStream;

            fn read_devices(&self) -> impl Iterator<Item = Device> {
                self.devices.iter().cloned()
            }

            fn try_open_device(
                &self,
                device_path: &DevicePath,
            ) -> Result<Self::StrokeStream, Self::DeviceHubError> {
                let device = self
                    .devices
                    .iter()
                    .find(|device| device.identity() == device_path)
                    .ok_or(fmt::Error)?;
                let device_name = device.maybe_name().unwrap().to_string();
                let key_strokes = vec![key_stroke_factory("KEY_A", KeyMotion::Press)].into_iter();
                Ok(StrokeStream {
                    device_name,
                    key_strokes,
                })
            }
        }
    }
}

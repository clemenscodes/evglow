mod error;
mod event;
mod stream;

pub use error::DeviceHubError;
pub use stream::StrokeStream;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evdev::KeyCode;
use evglow_application::port::device_hub;
use evglow_application::port::device_hub::record::DeviceRecord;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DeviceHub;

impl Layer for DeviceHub {
    type Layer = InfrastructureLayer;
}

impl Adapter for DeviceHub {}

impl Port for DeviceHub {}

impl DrivenPort for DeviceHub {}

impl DeviceHub {
    const KEYBOARD_CODES: [KeyCode; 2] = [KeyCode::KEY_A, KeyCode::KEY_SPACE];

    fn compose_record((path, device): (PathBuf, evdev::Device)) -> DeviceRecord {
        let device_path = path.display().to_string();
        let keyboard = Self::is_keyboard(&device);
        let maybe_name = device.name().map(String::from);
        let maybe_physical_path = device.physical_path().map(String::from);
        DeviceRecord::from((device_path, keyboard, maybe_name, maybe_physical_path))
    }

    fn is_keyboard(device: &evdev::Device) -> bool {
        device.supported_keys().is_some_and(|codes| {
            Self::KEYBOARD_CODES
                .into_iter()
                .all(|code| codes.contains(code))
        })
    }
}

impl device_hub::DeviceHub for DeviceHub {
    type DeviceHubError = DeviceHubError;
    type StrokeStream = StrokeStream;

    fn read_devices(&self) -> impl Iterator<Item = DeviceRecord> {
        evdev::enumerate().map(Self::compose_record)
    }

    fn try_open_device(
        &self,
        device_path: &str,
    ) -> Result<Self::StrokeStream, Self::DeviceHubError> {
        evdev::Device::open(device_path)
            .and_then(evdev::Device::into_event_stream)
            .map(StrokeStream::from)
            .map_err(DeviceHubError::from)
    }
}

impl From<()> for DeviceHub {
    fn from(_: ()) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evdev::{EventType, InputEvent};
    use evglow_application::port::device_hub::stroke::StrokeRecord;
    use evglow_application::port::device_hub::{DeviceHub as _, StrokeStream as _};
    use fixture::{DeviceFixture, KEY_CODE};
    use tokio::runtime::Builder;

    mod fixture {
        use super::*;
        use evdev::AttributeSet;
        use evdev::uinput::VirtualDevice;
        use std::process;

        pub const KEY_CODE: KeyCode = KeyCode::BTN_TRIGGER_HAPPY40;

        pub struct DeviceFixture {
            pub device: VirtualDevice,
            pub device_path: String,
            pub name: String,
        }

        impl From<(&str, &[KeyCode])> for DeviceFixture {
            fn from((text, codes): (&str, &[KeyCode])) -> Self {
                let name = format!("evglow {text} {}", process::id());
                let mut keys = AttributeSet::<KeyCode>::from_iter(codes.iter().copied());
                keys.insert(KEY_CODE);
                let mut device = VirtualDevice::builder()
                    .unwrap()
                    .name(&name)
                    .with_keys(&keys)
                    .unwrap()
                    .build()
                    .unwrap();
                let path = device
                    .enumerate_dev_nodes_blocking()
                    .unwrap()
                    .next()
                    .unwrap()
                    .unwrap();
                let device_path = path.display().to_string();
                while evdev::Device::open(&path).is_err() {
                    std::thread::yield_now();
                }
                Self {
                    device,
                    device_path,
                    name,
                }
            }
        }
    }

    #[test]
    fn a_keyboard_is_a_device_with_its_letters_and_its_space() {
        let codes = DeviceHub::KEYBOARD_CODES;
        let keyboard = DeviceFixture::from(("keyboard", codes.as_slice()));
        let peripheral = DeviceFixture::from(("button", [].as_slice()));

        let device_records: Vec<DeviceRecord> = DeviceHub::from(()).read_devices().collect();

        let outcomes = [&keyboard, &peripheral].map(|device_fixture| {
            device_records
                .iter()
                .find(|device_record| device_record.device_path() == device_fixture.device_path)
                .map(DeviceRecord::is_keyboard)
        });
        assert_eq!(outcomes, [Some(true), Some(false)]);
    }

    #[test]
    fn the_strokes_of_a_device_are_read_until_the_device_is_gone() {
        let runtime = Builder::new_current_thread().enable_io().build().unwrap();
        let mut keyboard = DeviceFixture::from(("strokes", [].as_slice()));
        let mut stroke_stream = runtime
            .block_on(async { DeviceHub.try_open_device(&keyboard.device_path) })
            .unwrap();
        let events = [1, 2, 0].map(|value| {
            let code = KEY_CODE.code();
            InputEvent::new(EventType::KEY.0, code, value)
        });
        for event in events {
            keyboard.device.emit(&[event]).unwrap();
        }

        let press = runtime.block_on(stroke_stream.try_read_stroke()).unwrap();
        let release = runtime.block_on(stroke_stream.try_read_stroke()).unwrap();
        let device_name = String::from(stroke_stream.device_name());
        let DeviceFixture { device, name, .. } = keyboard;
        drop(device);
        let error = runtime
            .block_on(stroke_stream.try_read_stroke())
            .unwrap_err();

        let key_name = String::from("BTN_TRIGGER_HAPPY40");
        let press_record = StrokeRecord::Press {
            key_name: key_name.clone(),
        };
        assert_eq!(press, press_record);
        assert_eq!(release, StrokeRecord::Release { key_name });
        assert_eq!(device_name, name);
        assert!(!error.to_string().is_empty());
    }

    #[test]
    fn a_file_that_is_no_device_is_an_error() {
        let outcome = DeviceHub.try_open_device("/dev/null");

        assert!(matches!(outcome, Err(DeviceHubError::Device { .. })));
    }
}

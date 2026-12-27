mod error;
mod event;
mod stream;

pub use error::DeviceHubError;
pub use stream::StrokeStream;

use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use evdev::KeyCode;
use evglow_application::port::device_hub;
use evglow_core_device::Device;
use evglow_core_device::kind::DeviceKind;
use evglow_core_device::name::DeviceName;
use evglow_core_device::path::DevicePath;
use evglow_core_device::physical_path::PhysicalPath;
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

    fn compose_device((path, device): (PathBuf, evdev::Device)) -> Device {
        let device_path = DevicePath::from(path.display().to_string());
        let device_kind = Self::resolve_kind(&device);
        let maybe_name = device.name().map(String::from).map(DeviceName::from);
        let maybe_physical_path = device
            .physical_path()
            .map(String::from)
            .map(PhysicalPath::from);
        Device::from((device_path, device_kind, maybe_name, maybe_physical_path))
    }

    fn resolve_kind(device: &evdev::Device) -> DeviceKind {
        let keyboard = device.supported_keys().is_some_and(|codes| {
            Self::KEYBOARD_CODES
                .into_iter()
                .all(|code| codes.contains(code))
        });
        if keyboard {
            return DeviceKind::Keyboard;
        }
        DeviceKind::Peripheral
    }
}

impl device_hub::DeviceHub for DeviceHub {
    type DeviceHubError = DeviceHubError;
    type StrokeStream = StrokeStream;

    fn read_devices(&self) -> impl Iterator<Item = Device> {
        evdev::enumerate().map(Self::compose_device)
    }

    fn try_open_device(
        &self,
        device_path: &DevicePath,
    ) -> Result<Self::StrokeStream, Self::DeviceHubError> {
        evdev::Device::open(device_path.text())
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
    use domain_driven_design_core::entity::Entity;
    use evdev::{EventType, InputEvent};
    use evglow_application::port::device_hub::{DeviceHub as _, StrokeStream as _};
    use evglow_core_key::motion::KeyMotion;
    use evglow_core_key::stroke::tests::fixture::key_stroke_factory;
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
            pub device_path: DevicePath,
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
                let device_path = DevicePath::from(path.display().to_string());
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

        let devices: Vec<Device> = DeviceHub::from(()).read_devices().collect();

        let kinds = [&keyboard, &peripheral].map(|device_fixture| {
            devices
                .iter()
                .find(|device| device.identity() == &device_fixture.device_path)
                .map(Device::device_kind)
        });
        assert_eq!(
            kinds,
            [Some(DeviceKind::Keyboard), Some(DeviceKind::Peripheral)]
        );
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

        let key_name = "BTN_TRIGGER_HAPPY40";
        assert_eq!(press, key_stroke_factory(key_name, KeyMotion::Press));
        assert_eq!(release, key_stroke_factory(key_name, KeyMotion::Release));
        assert_eq!(device_name, name);
        assert!(!error.to_string().is_empty());
    }

    #[test]
    fn a_file_that_is_no_device_is_an_error() {
        let device_path = DevicePath::from(String::from("/dev/null"));

        let outcome = DeviceHub.try_open_device(&device_path);

        assert!(matches!(outcome, Err(DeviceHubError::Device { .. })));
    }
}

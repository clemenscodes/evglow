mod adapters;

pub use adapters::Adapters;

use crate::port::concurrency::Concurrency;
use crate::port::device_hub::DeviceHub;
use crate::port::journal::Journal;
use crate::port::keyboard_channel::KeyboardChannel;
use crate::port::pattern::Pattern;
use crate::port::pause::Pause;
use crate::port::request_listener::RequestListener;
use crate::port::window_focus::WindowFocus;

pub trait Composition {
    type Concurrency: Concurrency;
    type DeviceHub: DeviceHub;
    type Journal: Journal;
    type KeyboardChannel: KeyboardChannel;
    type Pattern: Pattern;
    type Pause: Pause;
    type RequestListener: RequestListener;
    type WindowFocus: WindowFocus;
}

mod adapters;

pub use adapters::Adapters;

use crate::port::device_hub::DeviceHub;
use crate::port::journal::Journal;
use crate::port::keyboard_channel::KeyboardChannel;
use crate::port::pause::Pause;
use crate::port::request_listener::RequestListener;
use crate::port::window_focus::WindowFocus;
use evglow_core_window::pattern::Pattern;

pub trait Composition {
    type DeviceHub: DeviceHub;
    type Journal: Journal;
    type KeyboardChannel: KeyboardChannel;
    type Pattern: Pattern + Send + Sync;
    type Pause: Pause;
    type RequestListener: RequestListener;
    type WindowFocus: WindowFocus;
}

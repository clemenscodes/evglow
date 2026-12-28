use evglow_application::composition;
use evglow_infrastructure_concurrency_futures::Concurrency;
use evglow_infrastructure_device_hub_evdev::DeviceHub;
use evglow_infrastructure_journal_tracing_subscriber::Journal;
use evglow_infrastructure_keyboard_channel_tokio::KeyboardChannel;
use evglow_infrastructure_pattern_regular_expression::Pattern;
use evglow_infrastructure_pause_tokio::Pause;
use evglow_infrastructure_request_listener_axum::RequestListener;
use evglow_infrastructure_window_focus_hyprland::WindowFocus;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct Composition;

impl composition::Composition for Composition {
    type Concurrency = Concurrency;
    type DeviceHub = DeviceHub;
    type Journal = Journal;
    type KeyboardChannel = KeyboardChannel;
    type Pattern = Pattern;
    type Pause = Pause;
    type RequestListener = RequestListener<KeyboardChannel>;
    type WindowFocus = WindowFocus;
}

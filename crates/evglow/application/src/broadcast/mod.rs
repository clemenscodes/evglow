mod error;
mod filter;
mod streams;

pub use error::BroadcastError;

use crate::composition::{Adapters, Composition};
use crate::port::concurrency::Concurrency;
use crate::port::device_hub::{DeviceHub, StrokeStream};
use crate::port::journal::Journal;
use crate::port::journal::entry::JournalEntry;
use crate::port::keyboard_channel::KeyboardChannel;
use crate::port::keyboard_channel::signal::ChannelSignal;
use crate::port::pause::Pause;
use crate::port::request_listener::{RequestListener, RequestServer};
use crate::port::window_focus::record::WindowRecord;
use crate::port::window_focus::{WindowFocus, WindowFocusError, WindowStream};
use crate::setting::device::DeviceSetting;
use core::convert::Infallible;
use core::time::Duration;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_device::Device;
use evglow_core_keyboard::visibility::Visibility;
use filter::WindowFilter;
use std::net::SocketAddr;
use streams::StrokeStreams;

type CompositionStream<CompositionType> = <<CompositionType as Composition>::DeviceHub as DeviceHub>::StrokeStream;

type ListenerError<CompositionType> = <<CompositionType as Composition>::RequestListener as RequestListener>::RequestListenerError;

type CompositorError<CompositionType> = WindowFocusError<
    <<CompositionType as Composition>::WindowFocus as WindowFocus>::ConnectionError,
>;

pub struct KeyboardBroadcast<CompositionType: Composition> {
    adapters: Adapters<CompositionType>,
    device_setting: DeviceSetting,
    window_filter: WindowFilter<CompositionType::Pattern>,
    socket_address: SocketAddr,
}

impl<CompositionType: Composition> Layer for KeyboardBroadcast<CompositionType> {
    type Layer = ApplicationLayer;
}

impl<CompositionType: Composition> ApplicationService for KeyboardBroadcast<CompositionType> {}

impl<CompositionType: Composition> KeyboardBroadcast<CompositionType> {
    const RECONNECTION_INTERVAL: Duration = Duration::from_secs(1);

    pub async fn try_broadcast_keys(
        &self,
    ) -> Result<(), BroadcastError<ListenerError<CompositionType>>> {
        let stroke_streams = self.try_open_streams()?;
        let server = self
            .adapters
            .request_listener()
            .try_open_server(self.socket_address)
            .await
            .map_err(|error| BroadcastError::Listener { error })?;
        let socket_address = server.socket_address();
        let entry = JournalEntry::Address { socket_address };
        self.adapters.journal().write_entry(&entry);
        let strokes = stroke_streams
            .into_iter()
            .map(|stroke_stream| self.follow_strokes(stroke_stream));
        let concurrency = self.adapters.concurrency();
        let observation = concurrency
            .await_pair(self.follow_focus(), concurrency.await_sequence(strokes));
        let (server_outcome, ((), ())) = concurrency
            .await_pair(server.try_serve_requests(), observation)
            .await;
        server_outcome.map_err(|error| BroadcastError::Listener { error })
    }

    fn try_open_streams(
        &self,
    ) -> Result<
        StrokeStreams<CompositionStream<CompositionType>>,
        BroadcastError<ListenerError<CompositionType>>,
    > {
        let journal = self.adapters.journal();
        let devices: Vec<Device> = self
            .adapters
            .device_hub()
            .read_devices()
            .map(Device::from)
            .collect();
        let choice = self
            .device_setting
            .compose_selection()
            .choose_devices(&devices);
        for absent_fragment in choice.absent_fragments() {
            let name_fragment = absent_fragment.text();
            let entry = JournalEntry::FragmentAbsence { name_fragment };
            journal.write_entry(&entry);
        }
        let streams: StrokeStreams<_> = choice
            .device_paths()
            .iter()
            .flat_map(|device_path| self.open_stream(device_path.text()))
            .collect();
        if streams.contains_stream() {
            return Ok(streams);
        }
        Err(BroadcastError::DeviceAbsence)
    }

    fn open_stream(
        &self,
        device_path: &str,
    ) -> impl Iterator<Item = CompositionStream<CompositionType>> + use<CompositionType> {
        let journal = self.adapters.journal();
        let outcome = self.adapters.device_hub().try_open_device(device_path);
        match &outcome {
            Ok(stroke_stream) => {
                let device_name = stroke_stream.device_name();
                let entry = JournalEntry::Observation {
                    device_name,
                    device_path,
                };
                journal.write_entry(&entry);
            }
            Err(error) => {
                let entry = JournalEntry::DeviceError { device_path, error };
                journal.write_entry(&entry);
            }
        }
        outcome.into_iter()
    }

    async fn follow_strokes(&self, mut stroke_stream: CompositionStream<CompositionType>) {
        loop {
            match stroke_stream.try_read_stroke().await {
                Ok(stroke_record) => {
                    let signal = ChannelSignal::Stroke { stroke_record };
                    self.dispatch_signal(signal).await;
                }
                Err(error) => {
                    let device_name = stroke_stream.device_name();
                    let error = &error;
                    let entry = JournalEntry::StrokeError { device_name, error };
                    self.adapters.journal().write_entry(&entry);
                    return;
                }
            }
        }
    }

    async fn follow_focus(&self) {
        if self.window_filter.contains_pattern() {
            self.follow_windows().await;
        }
    }

    async fn follow_windows(&self) {
        loop {
            let Err(error) = self.try_follow_connection().await;
            match error {
                WindowFocusError::Absence => {
                    let entry = JournalEntry::CompositorAbsence;
                    self.adapters.journal().write_entry(&entry);
                    self.dispatch_signal(ChannelSignal::Publicity).await;
                    return;
                }
                WindowFocusError::Connection { .. } => {
                    let entry = JournalEntry::CompositorError { error: &error };
                    self.adapters.journal().write_entry(&entry);
                }
            }
            self.adapters
                .pause()
                .await_interval(Self::RECONNECTION_INTERVAL)
                .await;
        }
    }

    async fn try_follow_connection(&self) -> Result<Infallible, CompositorError<CompositionType>> {
        let window_focus = self.adapters.window_focus();
        let mut window_stream = window_focus.try_open_stream().await?;
        let mut window_record = window_focus.try_read_window().await?;
        let mut visibility = Visibility::default();
        loop {
            visibility = self.change_visibility(visibility, &window_record).await;
            window_record = window_stream
                .try_read_window()
                .await
                .map_err(|error| WindowFocusError::Connection { error })?;
        }
    }

    async fn change_visibility(
        &self,
        visibility: Visibility,
        window_record: &WindowRecord,
    ) -> Visibility {
        let next_visibility = self.window_filter.decide_visibility(window_record);
        if next_visibility != visibility {
            let entry = match next_visibility {
                Visibility::Publicity => JournalEntry::Publicity,
                Visibility::Privacy => JournalEntry::Privacy,
            };
            self.adapters.journal().write_entry(&entry);
        }
        let signal = ChannelSignal::from(next_visibility);
        self.dispatch_signal(signal).await;
        next_visibility
    }

    async fn dispatch_signal(&self, signal: ChannelSignal) {
        let outcome = self
            .adapters
            .keyboard_channel()
            .try_dispatch_signal(signal)
            .await;
        if let Err(error) = outcome {
            let entry = JournalEntry::ChannelError { error: &error };
            self.adapters.journal().write_entry(&entry);
        }
    }
}

impl<CompositionType: Composition>
    From<(
        Adapters<CompositionType>,
        DeviceSetting,
        Option<CompositionType::Pattern>,
        Option<CompositionType::Pattern>,
        SocketAddr,
    )> for KeyboardBroadcast<CompositionType>
{
    fn from(
        (adapters, device_setting, maybe_class_pattern, maybe_title_pattern, socket_address): (
            Adapters<CompositionType>,
            DeviceSetting,
            Option<CompositionType::Pattern>,
            Option<CompositionType::Pattern>,
            SocketAddr,
        ),
    ) -> Self {
        let window_filter = WindowFilter::from((maybe_class_pattern, maybe_title_pattern));
        Self {
            adapters,
            device_setting,
            window_filter,
            socket_address,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::device_hub::stroke::StrokeRecord;
    use crate::port::journal::tests::fixture::Journal;
    use crate::port::keyboard_channel::tests::fixture::KeyboardChannel;
    use crate::port::pattern::tests::fixture::pattern_factory;
    use crate::port::request_listener::tests::fixture::RequestListener;
    use crate::port::window_focus::record::tests::fixture::window_factory;
    use fixture::broadcast_factory;
    use futures::executor::block_on;

    mod fixture {
        use super::*;
        use crate::port::concurrency::tests::fixture::Concurrency;
        use crate::port::device_hub::record::tests::fixture::record_factory;
        use crate::port::device_hub::tests::fixture::DeviceHub;
        use crate::port::pattern::tests::fixture::Pattern;
        use crate::port::pause::tests::fixture::Pause;
        use crate::port::window_focus::tests::fixture::WindowFocus;

        pub(crate) struct FixtureComposition;

        impl Composition for FixtureComposition {
            type Concurrency = Concurrency;
            type DeviceHub = DeviceHub;
            type Journal = Journal;
            type KeyboardChannel = KeyboardChannel;
            type Pattern = Pattern;
            type Pause = Pause;
            type RequestListener = RequestListener;
            type WindowFocus = WindowFocus;
        }

        pub(crate) fn broadcast_factory(
            journal: &Journal,
            keyboard_channel: &KeyboardChannel,
            device_setting: DeviceSetting,
            maybe_title_pattern: Option<Pattern>,
            request_listener: RequestListener,
            windows: Vec<WindowRecord>,
        ) -> KeyboardBroadcast<FixtureComposition> {
            let device_record = record_factory("/dev/input/event3", true);
            let device_hub = DeviceHub::from(vec![device_record]);
            let next_windows = vec![
                window_factory("gamescope", "Counter-Strike 2"),
                window_factory("steam", "Counter-Strike 2"),
                window_factory("firefox", "Mail"),
            ];
            let streams = vec![next_windows];
            let window_focus = WindowFocus::from((windows, streams));
            let adapters = Adapters::from((
                Concurrency,
                device_hub,
                journal.clone(),
                keyboard_channel.clone(),
                Pause,
                request_listener,
                window_focus,
            ));
            let socket_address = SocketAddr::from(([0, 0, 0, 0], 7331));
            KeyboardBroadcast::from((
                adapters,
                device_setting,
                None,
                maybe_title_pattern,
                socket_address,
            ))
        }
    }

    #[test]
    fn every_stroke_of_a_device_reaches_the_channel_until_the_device_ends() {
        let journal = Journal::default();
        let keyboard_channel = KeyboardChannel::default();
        let device_setting = DeviceSetting::default();
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            device_setting,
            None,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );

        let outcome = block_on(broadcast.try_broadcast_keys());

        assert_eq!(outcome, Ok(()));
        let key_name = String::from("KEY_A");
        let stroke_record = StrokeRecord::Press { key_name };
        assert_eq!(
            keyboard_channel.signals(),
            [ChannelSignal::Stroke { stroke_record }]
        );
        let texts = journal.texts();
        assert_eq!(texts[0], r#"watching "Wooting" (/dev/input/event3)"#);
        assert!(texts[1].starts_with("UI on http://0.0.0.0:7331"));
        assert!(texts[2].starts_with(r#"read error on "Wooting": "#));
        assert_eq!(texts.len(), 3);
    }

    #[test]
    fn a_selection_without_a_device_is_an_error_and_names_what_is_absent() {
        let journal = Journal::default();
        let keyboard_channel = KeyboardChannel::default();
        let device_paths = vec![String::from("/dev/input/event9")];
        let device_names = vec![String::from("xremap")];
        let device_setting = DeviceSetting::from((device_paths, device_names));
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            device_setting,
            None,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );

        let outcome = block_on(broadcast.try_broadcast_keys());

        assert_eq!(outcome, Err(BroadcastError::DeviceAbsence));
        let texts = journal.texts();
        assert_eq!(texts[0], r#"--device-name "xremap" matched no devices"#);
        assert!(texts[1].starts_with("cannot open /dev/input/event9: "));
    }

    #[test]
    fn a_listener_that_does_not_open_and_a_server_that_ends_are_errors() {
        let error = core::fmt::Error;
        let listener = RequestListener {
            outcome: Err(error),
            server_outcome: Ok(()),
        };
        let next_listener = RequestListener {
            outcome: Ok(()),
            server_outcome: Err(error),
        };

        let outcomes = [listener, next_listener].map(|listener| {
            let broadcast = broadcast_factory(
                &Journal::default(),
                &KeyboardChannel::default(),
                DeviceSetting::default(),
                None,
                listener,
                Vec::new(),
            );
            block_on(broadcast.try_broadcast_keys())
        });

        assert_eq!(outcomes, [Err(BroadcastError::Listener { error }); 2]);
    }

    #[test]
    fn a_compositor_that_does_not_respond_is_tried_again() {
        let journal = Journal::default();
        let keyboard_channel = KeyboardChannel::default();
        let device_setting = DeviceSetting::default();
        let pattern = Some(pattern_factory("Counter-Strike 2"));
        let listener = RequestListener::default();
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            device_setting,
            pattern,
            listener,
            Vec::new(),
        );

        block_on(broadcast.follow_focus());

        assert_eq!(keyboard_channel.signals(), [ChannelSignal::Publicity]);
        let texts = journal.texts();
        assert!(texts[0].ends_with(", reconnecting"));
        assert!(texts[1].starts_with("Hyprland IPC not available"));
    }

    #[test]
    fn the_window_decides_the_visibility_until_the_compositor_is_gone() {
        let journal = Journal::default();
        let keyboard_channel = KeyboardChannel::default();
        let device_setting = DeviceSetting::default();
        let pattern = Some(pattern_factory("Counter-Strike 2"));
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            device_setting,
            pattern,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );

        block_on(broadcast.follow_focus());

        let expectation = [
            ChannelSignal::Privacy,
            ChannelSignal::Publicity,
            ChannelSignal::Publicity,
            ChannelSignal::Privacy,
            ChannelSignal::Publicity,
        ];
        assert_eq!(keyboard_channel.signals(), expectation);
        let texts = journal.texts();
        assert_eq!(texts[0], "privacy mode, suppressing key events");
        assert_eq!(texts[1], "active, resuming key events");
        assert_eq!(texts[2], "privacy mode, suppressing key events");
        assert!(texts[3].ends_with(", reconnecting"));
        assert!(texts[4].starts_with("Hyprland IPC not available"));
        assert_eq!(texts.len(), 5);
    }

    #[test]
    fn an_error_of_the_channel_is_an_entry_of_the_journal() {
        let journal = Journal::default();
        let keyboard_channel = KeyboardChannel {
            outcome: Err(core::fmt::Error),
            ..KeyboardChannel::default()
        };
        let device_setting = DeviceSetting::default();
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            device_setting,
            None,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );

        block_on(broadcast.dispatch_signal(ChannelSignal::Privacy));

        assert_eq!(journal.texts(), [core::fmt::Error.to_string()]);
    }
}

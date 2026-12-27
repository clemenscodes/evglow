mod error;
mod streams;

pub use error::BroadcastError;

use crate::composition::{Adapters, Composition};
use crate::port::device_hub::{DeviceHub, StrokeStream};
use crate::port::journal::Journal;
use crate::port::journal::entry::JournalEntry;
use crate::port::keyboard_channel::KeyboardChannel;
use crate::port::pause::Pause;
use crate::port::request_listener::{RequestListener, RequestServer};
use crate::port::window_focus::{WindowFocus, WindowFocusError, WindowStream};
use core::convert::Infallible;
use core::time::Duration;
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::specification::Specification;
use evglow_core_device::Device;
use evglow_core_device::path::DevicePath;
use evglow_core_device::selection::DeviceSelection;
use evglow_core_keyboard::signal::KeyboardSignal;
use evglow_core_keyboard::visibility::Visibility;
use evglow_core_window::Window;
use evglow_core_window::specification::WindowSpecification;
use futures::future::{join_all, join3};
use std::net::SocketAddr;
use streams::StrokeStreams;

type CompositionStream<CompositionType> = <<CompositionType as Composition>::DeviceHub as DeviceHub>::StrokeStream;

type ListenerError<CompositionType> = <<CompositionType as Composition>::RequestListener as RequestListener>::RequestListenerError;

type CompositorError<CompositionType> = WindowFocusError<
    <<CompositionType as Composition>::WindowFocus as WindowFocus>::ConnectionError,
>;

pub struct KeyboardBroadcast<CompositionType: Composition> {
    adapters: Adapters<CompositionType>,
    device_selection: DeviceSelection,
    maybe_window_specification: Option<WindowSpecification<CompositionType::Pattern>>,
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
        let (server_outcome, (), _) = join3(
            server.try_serve_requests(),
            self.follow_focus(),
            join_all(strokes),
        )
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
        let devices: Vec<Device> = self.adapters.device_hub().read_devices().collect();
        let choice = self.device_selection.choose_devices(&devices);
        for name_fragment in choice.absent_fragments() {
            let entry = JournalEntry::FragmentAbsence { name_fragment };
            journal.write_entry(&entry);
        }
        let streams: StrokeStreams<_> = choice
            .device_paths()
            .iter()
            .flat_map(|device_path| self.open_stream(device_path))
            .collect();
        if streams.contains_stream() {
            return Ok(streams);
        }
        Err(BroadcastError::DeviceAbsence)
    }

    fn open_stream(
        &self,
        device_path: &DevicePath,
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
                Ok(key_stroke) => {
                    let signal = KeyboardSignal::Stroke { key_stroke };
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
        if let Some(window_specification) = &self.maybe_window_specification {
            self.follow_windows(window_specification).await;
        }
    }

    async fn follow_windows(
        &self,
        window_specification: &WindowSpecification<CompositionType::Pattern>,
    ) {
        loop {
            let Err(error) = self.try_follow_connection(window_specification).await;
            match error {
                WindowFocusError::Absence => {
                    let entry = JournalEntry::CompositorAbsence;
                    self.adapters.journal().write_entry(&entry);
                    let visibility = Visibility::Publicity;
                    let signal = KeyboardSignal::Visibility { visibility };
                    self.dispatch_signal(signal).await;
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

    async fn try_follow_connection(
        &self,
        window_specification: &WindowSpecification<CompositionType::Pattern>,
    ) -> Result<Infallible, CompositorError<CompositionType>> {
        let window_focus = self.adapters.window_focus();
        let mut window_stream = window_focus.try_open_stream().await?;
        let mut window = window_focus.try_read_window().await?;
        let mut visibility = Visibility::default();
        loop {
            visibility = self
                .change_visibility(window_specification, visibility, &window)
                .await;
            window = window_stream
                .try_read_window()
                .await
                .map_err(|error| WindowFocusError::Connection { error })?;
        }
    }

    async fn change_visibility(
        &self,
        window_specification: &WindowSpecification<CompositionType::Pattern>,
        visibility: Visibility,
        window: &Window,
    ) -> Visibility {
        let candidate_decision = window_specification.decide_acceptance(window);
        let next_visibility = Visibility::from(candidate_decision);
        if next_visibility != visibility {
            let entry = JournalEntry::Visibility {
                visibility: next_visibility,
            };
            self.adapters.journal().write_entry(&entry);
        }
        let signal = KeyboardSignal::Visibility {
            visibility: next_visibility,
        };
        self.dispatch_signal(signal).await;
        next_visibility
    }

    async fn dispatch_signal(&self, signal: KeyboardSignal) {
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
        DeviceSelection,
        Option<CompositionType::Pattern>,
        Option<CompositionType::Pattern>,
        SocketAddr,
    )> for KeyboardBroadcast<CompositionType>
{
    fn from(
        (adapters, device_selection, maybe_class_pattern, maybe_title_pattern, socket_address): (
            Adapters<CompositionType>,
            DeviceSelection,
            Option<CompositionType::Pattern>,
            Option<CompositionType::Pattern>,
            SocketAddr,
        ),
    ) -> Self {
        let presence = maybe_class_pattern.is_some() || maybe_title_pattern.is_some();
        let window_specification = WindowSpecification::from((
            maybe_class_pattern,
            maybe_title_pattern,
        ));
        let maybe_window_specification = presence.then_some(window_specification);
        Self {
            adapters,
            device_selection,
            maybe_window_specification,
            socket_address,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::journal::tests::fixture::Journal;
    use crate::port::keyboard_channel::tests::fixture::KeyboardChannel;
    use crate::port::request_listener::tests::fixture::RequestListener;
    use evglow_core_device::fragment::NameFragment;
    use evglow_core_key::motion::KeyMotion;
    use evglow_core_key::stroke::tests::fixture::key_stroke_factory;
    use evglow_core_window::pattern::tests::fixture::pattern_factory;
    use evglow_core_window::tests::fixture::window_factory;
    use fixture::{broadcast_factory, visibility_factory};
    use futures::executor::block_on;

    mod fixture {
        use super::*;
        use crate::port::device_hub::tests::fixture::DeviceHub;
        use crate::port::pause::tests::fixture::Pause;
        use crate::port::window_focus::tests::fixture::WindowFocus;
        use evglow_core_device::tests::fixture::device_factory;
        use evglow_core_window::pattern::tests::fixture::Pattern;

        pub(crate) struct FixtureComposition;

        impl Composition for FixtureComposition {
            type DeviceHub = DeviceHub;
            type Journal = Journal;
            type KeyboardChannel = KeyboardChannel;
            type Pattern = Pattern;
            type Pause = Pause;
            type RequestListener = RequestListener;
            type WindowFocus = WindowFocus;
        }

        pub fn visibility_factory(visibility: Visibility) -> KeyboardSignal {
            KeyboardSignal::Visibility { visibility }
        }

        pub(crate) fn broadcast_factory(
            journal: &Journal,
            keyboard_channel: &KeyboardChannel,
            device_selection: DeviceSelection,
            maybe_title_pattern: Option<Pattern>,
            request_listener: RequestListener,
            windows: Vec<Window>,
        ) -> KeyboardBroadcast<FixtureComposition> {
            let device = device_factory("/dev/input/event3", "Wooting", "usb/input0");
            let device_hub = DeviceHub::from(vec![device]);
            let last_window = window_factory("firefox", "Mail");
            let window = window_factory("gamescope", "Counter-Strike 2");
            let next_window = window_factory("steam", "Counter-Strike 2");
            let streams = vec![vec![window, next_window, last_window]];
            let window_focus = WindowFocus::from((windows, streams));
            let adapters = Adapters::from((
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
                device_selection,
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
        let selection = DeviceSelection::default();
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            selection,
            None,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );

        let outcome = block_on(broadcast.try_broadcast_keys());

        assert_eq!(outcome, Ok(()));
        let key_stroke = key_stroke_factory("KEY_A", KeyMotion::Press);
        assert_eq!(
            keyboard_channel.signals(),
            [KeyboardSignal::Stroke { key_stroke }]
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
        let device_path = DevicePath::from(String::from("/dev/input/event9"));
        let name_fragment = NameFragment::from(String::from("xremap"));
        let selection = DeviceSelection::from((vec![device_path], vec![name_fragment]));
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            selection,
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
                DeviceSelection::default(),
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
        let selection = DeviceSelection::default();
        let pattern = Some(pattern_factory("Counter-Strike 2"));
        let listener = RequestListener::default();
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            selection,
            pattern,
            listener,
            Vec::new(),
        );

        block_on(broadcast.follow_focus());

        let signal = visibility_factory(Visibility::Publicity);
        assert_eq!(keyboard_channel.signals(), [signal]);
        let texts = journal.texts();
        assert!(texts[0].ends_with(", reconnecting"));
        assert!(texts[1].starts_with("Hyprland IPC not available"));
    }

    #[test]
    fn the_window_decides_the_visibility_until_the_compositor_is_gone() {
        let journal = Journal::default();
        let keyboard_channel = KeyboardChannel::default();
        let selection = DeviceSelection::default();
        let pattern = Some(pattern_factory("Counter-Strike 2"));
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            selection,
            pattern,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );

        block_on(broadcast.follow_focus());

        let visibilities = [
            Visibility::Privacy,
            Visibility::Publicity,
            Visibility::Publicity,
            Visibility::Privacy,
            Visibility::Publicity,
        ];
        assert_eq!(
            keyboard_channel.signals(),
            visibilities.map(visibility_factory)
        );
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
        let selection = DeviceSelection::default();
        let broadcast = broadcast_factory(
            &journal,
            &keyboard_channel,
            selection,
            None,
            RequestListener::default(),
            vec![window_factory("firefox", "Mail")],
        );
        let signal = visibility_factory(Visibility::Privacy);

        block_on(broadcast.dispatch_signal(signal));

        assert_eq!(journal.texts(), [core::fmt::Error.to_string()]);
    }
}

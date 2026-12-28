mod change;

pub use change::StateChange;

use crate::port::keyboard_channel::event::ViewerEvent;
use crate::port::keyboard_channel::signal::ChannelSignal;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_keyboard::Keyboard;
use evglow_core_keyboard::signal::KeyboardSignal;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ChannelState {
    keyboard: Keyboard,
}

impl Layer for ChannelState {
    type Layer = ApplicationLayer;
}

impl ChannelState {
    pub fn compose_snapshot(&self) -> ViewerEvent {
        let event = self.keyboard.compose_snapshot();
        ViewerEvent::from(event)
    }

    pub fn receive_signal(self, channel_signal: ChannelSignal) -> StateChange {
        let signal = KeyboardSignal::from(channel_signal);
        let change = self.keyboard.receive_signal(signal);
        StateChange::from(change)
    }
}

impl From<Keyboard> for ChannelState {
    fn from(keyboard: Keyboard) -> Self {
        Self { keyboard }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::device_hub::stroke::StrokeRecord;

    #[test]
    fn every_signal_changes_the_state_and_is_an_event_of_the_viewers() {
        let key_name = String::from("KEY_A");
        let press = ChannelSignal::Stroke {
            stroke_record: StrokeRecord::Press {
                key_name: key_name.clone(),
            },
        };
        let release = ChannelSignal::Stroke {
            stroke_record: StrokeRecord::Release {
                key_name: key_name.clone(),
            },
        };
        let signals = [
            press,
            release,
            ChannelSignal::Privacy,
            ChannelSignal::Publicity,
            ChannelSignal::Publicity,
        ];

        let (state, events) = signals.into_iter().fold(
            (ChannelState::default(), Vec::new()),
            |(state, mut events), signal| {
                let change = state.receive_signal(signal);
                events.push(change.maybe_event().cloned());
                (change.state().clone(), events)
            },
        );

        let snapshot = ViewerEvent::Snapshot {
            key_names: Vec::new(),
        };
        let expectation = [
            Some(ViewerEvent::Press {
                key_name: key_name.clone(),
            }),
            Some(ViewerEvent::Release { key_name }),
            Some(ViewerEvent::Privacy),
            Some(snapshot.clone()),
            None,
        ];
        assert_eq!(events, expectation);
        assert_eq!(state.compose_snapshot(), snapshot);
    }

    #[test]
    fn a_snapshot_names_every_pressed_key() {
        let key_name = String::from("KEY_A");
        let stroke_record = StrokeRecord::Press {
            key_name: key_name.clone(),
        };
        let signal = ChannelSignal::Stroke { stroke_record };

        let change = ChannelState::default().receive_signal(signal);

        let key_names = vec![key_name];
        let expectation = ViewerEvent::Snapshot { key_names };
        assert_eq!(change.state().compose_snapshot(), expectation);
    }
}

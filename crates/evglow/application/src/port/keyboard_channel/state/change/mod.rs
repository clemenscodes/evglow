use crate::port::keyboard_channel::event::ViewerEvent;
use crate::port::keyboard_channel::state::ChannelState;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_keyboard::change::KeyboardChange;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StateChange {
    state: ChannelState,
    maybe_event: Option<ViewerEvent>,
}

impl Layer for StateChange {
    type Layer = ApplicationLayer;
}

impl StateChange {
    pub fn state(&self) -> &ChannelState {
        &self.state
    }

    pub fn maybe_event(&self) -> Option<&ViewerEvent> {
        self.maybe_event.as_ref()
    }
}

impl From<KeyboardChange> for StateChange {
    fn from(change: KeyboardChange) -> Self {
        let state = ChannelState::from(change.keyboard().clone());
        let maybe_event = change.maybe_event().cloned().map(ViewerEvent::from);
        Self { state, maybe_event }
    }
}

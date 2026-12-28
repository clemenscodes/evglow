#![no_std]

extern crate alloc;

pub mod change;
pub mod event;
pub mod signal;
pub mod visibility;

use change::KeyboardChange;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use event::KeyboardEvent;
use evglow_core_key::motion::KeyMotion;
use evglow_core_key::set::KeySet;
use evglow_core_key::stroke::KeyStroke;
use signal::KeyboardSignal;
use visibility::Visibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Keyboard {
    key_set: KeySet,
    visibility: Visibility,
}

impl Layer for Keyboard {
    type Layer = DomainLayer;
}

impl ValueObject for Keyboard {}

impl Keyboard {
    pub fn compose_snapshot(&self) -> KeyboardEvent {
        match self.visibility {
            Visibility::Publicity => {
                let key_set = self.key_set.clone();
                KeyboardEvent::Snapshot { key_set }
            }
            Visibility::Privacy => KeyboardEvent::Privacy,
        }
    }

    pub fn receive_signal(self, signal: KeyboardSignal) -> KeyboardChange {
        match signal {
            KeyboardSignal::Stroke { key_stroke } => self.receive_stroke(key_stroke),
            KeyboardSignal::Visibility { visibility } => self.change_visibility(visibility),
        }
    }

    fn receive_stroke(self, key_stroke: KeyStroke) -> KeyboardChange {
        match self.visibility {
            Visibility::Publicity => self.change_key_set(key_stroke),
            Visibility::Privacy => KeyboardChange::from(self),
        }
    }

    fn change_key_set(self, key_stroke: KeyStroke) -> KeyboardChange {
        let Self {
            key_set,
            visibility,
        } = self;
        let key = key_stroke.key().clone();
        let (next_key_set, event) = match key_stroke.key_motion() {
            KeyMotion::Press => (
                key_set.insert_key(key.clone()),
                KeyboardEvent::Press { key },
            ),
            KeyMotion::Release => (key_set.remove_key(&key), KeyboardEvent::Release { key }),
        };
        let keyboard = Self {
            key_set: next_key_set,
            visibility,
        };
        KeyboardChange::from((keyboard, event))
    }

    fn change_visibility(self, visibility: Visibility) -> KeyboardChange {
        if self.visibility == visibility {
            return KeyboardChange::from(self);
        }
        let key_set = KeySet::default();
        let keyboard = Self {
            key_set,
            visibility,
        };
        let event = keyboard.compose_snapshot();
        KeyboardChange::from((keyboard, event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use evglow_core_key::stroke::tests::fixture::key_stroke_factory;
    use evglow_core_key::tests::fixture::key_factory;

    mod fixture {
        use super::*;
        use alloc::vec::Vec;

        pub fn press_factory(name: &str) -> KeyboardSignal {
            let key_stroke = key_stroke_factory(name, KeyMotion::Press);
            KeyboardSignal::Stroke { key_stroke }
        }

        pub fn release_factory(name: &str) -> KeyboardSignal {
            let key_stroke = key_stroke_factory(name, KeyMotion::Release);
            KeyboardSignal::Stroke { key_stroke }
        }

        pub fn keyboard_factory(signals: Vec<KeyboardSignal>) -> Keyboard {
            signals
                .into_iter()
                .fold(Keyboard::default(), |keyboard, signal| {
                    keyboard.receive_signal(signal).keyboard().clone()
                })
        }
    }

    const PRIVACY: KeyboardSignal = KeyboardSignal::Visibility {
        visibility: Visibility::Privacy,
    };

    const PUBLICITY: KeyboardSignal = KeyboardSignal::Visibility {
        visibility: Visibility::Publicity,
    };

    #[test]
    fn a_press_adds_its_key_to_the_snapshot_and_is_an_event() {
        let signal = fixture::press_factory("KEY_A");

        let change = Keyboard::default().receive_signal(signal);

        let key = key_factory("KEY_A");
        let key_set = KeySet::from_iter([key.clone()]);
        let snapshot = change.keyboard().compose_snapshot();
        assert_eq!(snapshot, KeyboardEvent::Snapshot { key_set });
        assert_eq!(change.maybe_event(), Some(&KeyboardEvent::Press { key }));
    }

    #[test]
    fn a_release_removes_its_key_from_the_snapshot_and_is_an_event() {
        let signals = vec![
            fixture::press_factory("KEY_A"),
            fixture::press_factory("KEY_B"),
        ];
        let keyboard = fixture::keyboard_factory(signals);

        let change = keyboard.receive_signal(fixture::release_factory("KEY_A"));

        let key = key_factory("KEY_A");
        let key_set = KeySet::from_iter([key_factory("KEY_B")]);
        let snapshot = change.keyboard().compose_snapshot();
        assert_eq!(snapshot, KeyboardEvent::Snapshot { key_set });
        assert_eq!(change.maybe_event(), Some(&KeyboardEvent::Release { key }));
    }

    #[test]
    fn privacy_forgets_every_key_and_is_an_event() {
        let keyboard = fixture::keyboard_factory(vec![fixture::press_factory("KEY_A")]);

        let change = keyboard.receive_signal(PRIVACY);

        let snapshot = change.keyboard().compose_snapshot();
        assert_eq!(snapshot, KeyboardEvent::Privacy);
        assert_eq!(change.maybe_event(), Some(&KeyboardEvent::Privacy));
        let next_change = change.keyboard().clone().receive_signal(PUBLICITY);
        let key_set = KeySet::default();
        let event = KeyboardEvent::Snapshot { key_set };
        assert_eq!(next_change.maybe_event(), Some(&event));
    }

    #[test]
    fn a_stroke_in_privacy_changes_nothing() {
        let keyboard = fixture::keyboard_factory(vec![PRIVACY]);

        let change = keyboard
            .clone()
            .receive_signal(fixture::press_factory("KEY_A"));

        assert_eq!(change.keyboard(), &keyboard);
        assert_eq!(change.maybe_event(), None);
    }

    #[test]
    fn the_same_visibility_changes_nothing() {
        let keyboard = fixture::keyboard_factory(vec![fixture::press_factory("KEY_A")]);

        let change = keyboard.clone().receive_signal(PUBLICITY);

        assert_eq!(change.keyboard(), &keyboard);
        assert_eq!(change.maybe_event(), None);
    }
}

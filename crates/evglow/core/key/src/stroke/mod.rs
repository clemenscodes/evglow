use crate::Key;
use crate::motion::KeyMotion;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyStroke {
    key: Key,
    key_motion: KeyMotion,
}

impl Layer for KeyStroke {
    type Layer = DomainLayer;
}

impl ValueObject for KeyStroke {}

impl KeyStroke {
    pub fn key(&self) -> &Key {
        &self.key
    }

    pub fn key_motion(&self) -> KeyMotion {
        self.key_motion
    }
}

impl From<(Key, KeyMotion)> for KeyStroke {
    fn from((key, key_motion): (Key, KeyMotion)) -> Self {
        Self { key, key_motion }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::Key;
        use crate::motion::KeyMotion;
        use crate::stroke::KeyStroke;
        use alloc::string::String;

        pub fn key_stroke_factory(name: &str, key_motion: KeyMotion) -> KeyStroke {
            let key = Key::from(String::from(name));
            KeyStroke::from((key, key_motion))
        }
    }

    #[test]
    fn a_stroke_yields_its_key_and_its_motion() {
        let key_stroke = fixture::key_stroke_factory("KEY_A", KeyMotion::Press);

        let key = key_stroke.key();
        let key_motion = key_stroke.key_motion();

        assert_eq!(key.name(), "KEY_A");
        assert_eq!(key_motion, KeyMotion::Press);
    }
}

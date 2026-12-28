use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_key::Key;
use evglow_core_key::motion::KeyMotion;
use evglow_core_key::stroke::KeyStroke;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StrokeRecord {
    Press { key_name: String },
    Release { key_name: String },
}

impl Layer for StrokeRecord {
    type Layer = ApplicationLayer;
}

impl From<StrokeRecord> for KeyStroke {
    fn from(stroke_record: StrokeRecord) -> Self {
        let (key_name, key_motion) = match stroke_record {
            StrokeRecord::Press { key_name } => (key_name, KeyMotion::Press),
            StrokeRecord::Release { key_name } => (key_name, KeyMotion::Release),
        };
        let key = Key::from(key_name);
        Self::from((key, key_motion))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_the_stroke_of_its_key() {
        let key_name = String::from("KEY_A");
        let key = Key::from(key_name.clone());
        let press = StrokeRecord::Press {
            key_name: key_name.clone(),
        };
        let release = StrokeRecord::Release { key_name };

        let key_strokes = [press, release].map(KeyStroke::from);

        let expectation = [KeyMotion::Press, KeyMotion::Release]
            .map(|key_motion| KeyStroke::from((key.clone(), key_motion)));
        assert_eq!(key_strokes, expectation);
    }
}

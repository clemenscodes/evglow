use crate::port::device_hub::stroke::StrokeRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use evglow_core_key::stroke::KeyStroke;
use evglow_core_keyboard::signal::KeyboardSignal;
use evglow_core_keyboard::visibility::Visibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChannelSignal {
    Stroke { stroke_record: StrokeRecord },
    Publicity,
    Privacy,
}

impl Layer for ChannelSignal {
    type Layer = ApplicationLayer;
}

impl From<Visibility> for ChannelSignal {
    fn from(visibility: Visibility) -> Self {
        match visibility {
            Visibility::Publicity => Self::Publicity,
            Visibility::Privacy => Self::Privacy,
        }
    }
}

impl From<ChannelSignal> for KeyboardSignal {
    fn from(channel_signal: ChannelSignal) -> Self {
        match channel_signal {
            ChannelSignal::Stroke { stroke_record } => {
                let key_stroke = KeyStroke::from(stroke_record);
                Self::Stroke { key_stroke }
            }
            ChannelSignal::Publicity => {
                let visibility = Visibility::Publicity;
                Self::Visibility { visibility }
            }
            ChannelSignal::Privacy => {
                let visibility = Visibility::Privacy;
                Self::Visibility { visibility }
            }
        }
    }
}

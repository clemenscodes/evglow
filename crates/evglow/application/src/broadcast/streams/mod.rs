use crate::port::device_hub::StrokeStream;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::vec;

#[derive(Debug)]
pub struct StrokeStreams<StreamType> {
    streams: Vec<StreamType>,
}

impl<StreamType> Layer for StrokeStreams<StreamType> {
    type Layer = ApplicationLayer;
}

impl<StreamType> StrokeStreams<StreamType> {
    pub(crate) fn contains_stream(&self) -> bool {
        !self.streams.is_empty()
    }
}

impl<StreamType: StrokeStream> FromIterator<StreamType> for StrokeStreams<StreamType> {
    fn from_iter<Sequence: IntoIterator<Item = StreamType>>(sequence: Sequence) -> Self {
        let streams = Vec::from_iter(sequence);
        Self { streams }
    }
}

impl<StreamType> IntoIterator for StrokeStreams<StreamType> {
    type Item = StreamType;
    type IntoIter = vec::IntoIter<StreamType>;

    fn into_iter(self) -> Self::IntoIter {
        self.streams.into_iter()
    }
}

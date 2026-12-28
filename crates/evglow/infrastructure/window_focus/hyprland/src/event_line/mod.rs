use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::window_focus::record::WindowRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct EventLine {
    text: String,
}

impl Layer for EventLine {
    type Layer = InfrastructureLayer;
}

impl EventLine {
    const WINDOW_PREFIX: &'static str = "activewindow>>";

    pub(crate) fn maybe_window(&self) -> Option<WindowRecord> {
        self.text
            .strip_prefix(Self::WINDOW_PREFIX)
            .map(Self::parse_window)
    }

    fn parse_window(text: &str) -> WindowRecord {
        let (class, title) = text.split_once(',').unwrap_or((text, ""));
        let window_texts = (class.trim().to_owned(), title.trim().to_owned());
        WindowRecord::from(window_texts)
    }
}

impl From<String> for EventLine {
    fn from(text: String) -> Self {
        Self { text }
    }
}

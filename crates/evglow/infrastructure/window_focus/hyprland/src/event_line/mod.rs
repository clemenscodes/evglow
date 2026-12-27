use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use evglow_core_window::Window;
use evglow_core_window::class::WindowClass;
use evglow_core_window::title::WindowTitle;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct EventLine {
    text: String,
}

impl Layer for EventLine {
    type Layer = InfrastructureLayer;
}

impl EventLine {
    const WINDOW_PREFIX: &'static str = "activewindow>>";

    pub(crate) fn maybe_window(&self) -> Option<Window> {
        self.text
            .strip_prefix(Self::WINDOW_PREFIX)
            .map(Self::parse_window)
    }

    fn parse_window(text: &str) -> Window {
        let (class, title) = text.split_once(',').unwrap_or((text, ""));
        let window_class = WindowClass::from(class.trim().to_owned());
        let window_title = WindowTitle::from(title.trim().to_owned());
        Window::from((window_class, window_title))
    }
}

impl From<String> for EventLine {
    fn from(text: String) -> Self {
        Self { text }
    }
}

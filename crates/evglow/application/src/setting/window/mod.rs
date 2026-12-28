use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowSetting {
    maybe_class_pattern: Option<String>,
    maybe_title_pattern: Option<String>,
}

impl Layer for WindowSetting {
    type Layer = ApplicationLayer;
}

impl WindowSetting {
    const ABSENT_TEXT: &'static str = "(unset)";

    pub fn maybe_class_pattern(&self) -> Option<&str> {
        self.maybe_class_pattern.as_deref()
    }

    pub fn maybe_title_pattern(&self) -> Option<&str> {
        self.maybe_title_pattern.as_deref()
    }

    pub(crate) fn merge_setting(self, fallback: Self) -> Self {
        let maybe_class_pattern = self.maybe_class_pattern.or(fallback.maybe_class_pattern);
        let maybe_title_pattern = self.maybe_title_pattern.or(fallback.maybe_title_pattern);
        Self {
            maybe_class_pattern,
            maybe_title_pattern,
        }
    }
}

impl From<(Option<String>, Option<String>)> for WindowSetting {
    fn from((maybe_class_pattern, maybe_title_pattern): (Option<String>, Option<String>)) -> Self {
        Self {
            maybe_class_pattern,
            maybe_title_pattern,
        }
    }
}

impl fmt::Display for WindowSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let class_text = self.maybe_class_pattern().unwrap_or(Self::ABSENT_TEXT);
        let title_text = self.maybe_title_pattern().unwrap_or(Self::ABSENT_TEXT);
        write!(formatter, "class = {class_text}, title = {title_text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_precedes_its_fallback_pattern_by_pattern() {
        let class_pattern = Some(String::from("gamescope"));
        let title_pattern = Some(String::from("Counter-Strike 2"));
        let setting = WindowSetting::from((class_pattern, None));
        let fallback = WindowSetting::from((Some(String::from("firefox")), title_pattern));

        let window_setting = setting.merge_setting(fallback);

        assert_eq!(window_setting.maybe_class_pattern(), Some("gamescope"));
        assert_eq!(
            window_setting.maybe_title_pattern(),
            Some("Counter-Strike 2")
        );
        assert_eq!(
            window_setting.to_string(),
            "class = gamescope, title = Counter-Strike 2"
        );
    }

    #[test]
    fn an_absent_pattern_reads_as_unset() {
        let window_setting = WindowSetting::default();

        let text = window_setting.to_string();

        assert_eq!(text, "class = (unset), title = (unset)");
    }
}

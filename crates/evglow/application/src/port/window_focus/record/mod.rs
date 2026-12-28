use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowRecord {
    class: String,
    title: String,
}

impl Layer for WindowRecord {
    type Layer = ApplicationLayer;
}

impl WindowRecord {
    pub fn class(&self) -> &str {
        &self.class
    }

    pub fn title(&self) -> &str {
        &self.title
    }
}

impl From<(String, String)> for WindowRecord {
    fn from((class, title): (String, String)) -> Self {
        Self { class, title }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::port::window_focus::record::WindowRecord;

        pub(crate) fn window_factory(class: &str, title: &str) -> WindowRecord {
            WindowRecord::from((String::from(class), String::from(title)))
        }
    }

    #[test]
    fn a_window_yields_its_class_and_its_title() {
        let window_record = fixture::window_factory("gamescope", "Counter-Strike 2");

        assert_eq!(window_record.class(), "gamescope");
        assert_eq!(window_record.title(), "Counter-Strike 2");
    }
}

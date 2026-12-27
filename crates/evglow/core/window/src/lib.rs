pub mod class;
pub mod pattern;
pub mod specification;
pub mod title;

use class::WindowClass;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use title::WindowTitle;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Window {
    window_class: WindowClass,
    window_title: WindowTitle,
}

impl Layer for Window {
    type Layer = DomainLayer;
}

impl ValueObject for Window {}

impl Window {
    pub fn window_class(&self) -> &WindowClass {
        &self.window_class
    }

    pub fn window_title(&self) -> &WindowTitle {
        &self.window_title
    }
}

impl From<(WindowClass, WindowTitle)> for Window {
    fn from((window_class, window_title): (WindowClass, WindowTitle)) -> Self {
        Self {
            window_class,
            window_title,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {

    pub mod fixture {
        use crate::Window;
        use crate::class::WindowClass;
        use crate::title::WindowTitle;

        pub fn window_factory(class: &str, title: &str) -> Window {
            let window_class = WindowClass::from(String::from(class));
            let window_title = WindowTitle::from(String::from(title));
            Window::from((window_class, window_title))
        }
    }

    #[test]
    fn a_window_yields_its_class_and_its_title() {
        let window = fixture::window_factory("gamescope", "Counter-Strike 2");

        let window_class = window.window_class();
        let window_title = window.window_title();

        assert_eq!(window_class.text(), "gamescope");
        assert_eq!(window_title.text(), "Counter-Strike 2");
    }
}

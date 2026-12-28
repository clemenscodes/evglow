use domain_driven_design_application::port::DrivenPort;

pub trait Pattern: DrivenPort + Send + Sync {
    fn is_match(&self, text: &str) -> bool;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct Pattern {
            text: String,
        }

        impl Layer for Pattern {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Pattern {}

        impl Port for Pattern {}

        impl DrivenPort for Pattern {}

        impl crate::port::pattern::Pattern for Pattern {
            fn is_match(&self, text: &str) -> bool {
                self.text == text
            }
        }

        pub(crate) fn pattern_factory(text: &str) -> Pattern {
            let text = String::from(text);
            Pattern { text }
        }
    }
}

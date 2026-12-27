use domain_driven_design_core::port::DrivenPort;
use domain_driven_design_core::specification::CandidateDecision;

pub trait Pattern: DrivenPort {
    fn decide_match(&self, text: &str) -> CandidateDecision;
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_core::port::{DrivenPort, Port};
        use domain_driven_design_core::specification::CandidateDecision;

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct Pattern {
            pub text: String,
        }

        impl Layer for Pattern {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Pattern {}

        impl Port for Pattern {}

        impl DrivenPort for Pattern {}

        impl crate::pattern::Pattern for Pattern {
            fn decide_match(&self, text: &str) -> CandidateDecision {
                CandidateDecision::from(self.text == text)
            }
        }

        pub fn pattern_factory(text: &str) -> Pattern {
            let text = String::from(text);
            Pattern { text }
        }
    }
}

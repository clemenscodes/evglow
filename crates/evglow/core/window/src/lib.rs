#![no_std]

pub mod specification;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::CandidateDecision;
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct WindowMatch {
    maybe_class_decision: Option<CandidateDecision>,
    maybe_title_decision: Option<CandidateDecision>,
}

impl Layer for WindowMatch {
    type Layer = DomainLayer;
}

impl ValueObject for WindowMatch {}

impl WindowMatch {
    pub fn maybe_class_decision(&self) -> Option<CandidateDecision> {
        self.maybe_class_decision
    }

    pub fn maybe_title_decision(&self) -> Option<CandidateDecision> {
        self.maybe_title_decision
    }
}

impl From<(Option<CandidateDecision>, Option<CandidateDecision>)> for WindowMatch {
    fn from(
        (maybe_class_decision, maybe_title_decision): (
            Option<CandidateDecision>,
            Option<CandidateDecision>,
        ),
    ) -> Self {
        Self {
            maybe_class_decision,
            maybe_title_decision,
        }
    }
}

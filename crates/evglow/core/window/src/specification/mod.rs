use crate::WindowMatch;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct WindowSpecification;

impl Layer for WindowSpecification {
    type Layer = DomainLayer;
}

impl Specification<WindowMatch> for WindowSpecification {
    fn decide_acceptance(&self, window_match: &WindowMatch) -> CandidateDecision {
        let class_decision = window_match
            .maybe_class_decision()
            .unwrap_or(CandidateDecision::Acceptance);
        let title_decision = window_match
            .maybe_title_decision()
            .unwrap_or(CandidateDecision::Acceptance);
        class_decision & title_decision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_accepted_where_both_texts_match() {
        let acceptance = Some(CandidateDecision::Acceptance);
        let rejection = Some(CandidateDecision::Rejection);
        let window_matches = [
            (acceptance, acceptance),
            (acceptance, rejection),
            (rejection, acceptance),
        ]
        .map(WindowMatch::from);

        let outcomes = window_matches
            .map(|window_match| WindowSpecification.decide_acceptance(&window_match));

        let expectation = [
            CandidateDecision::Acceptance,
            CandidateDecision::Rejection,
            CandidateDecision::Rejection,
        ];
        assert_eq!(outcomes, expectation);
    }

    #[test]
    fn a_text_without_a_pattern_is_accepted() {
        let window_match = WindowMatch::from((None, Some(CandidateDecision::Acceptance)));

        let outcome = WindowSpecification.decide_acceptance(&window_match);

        assert_eq!(outcome, CandidateDecision::Acceptance);
    }
}

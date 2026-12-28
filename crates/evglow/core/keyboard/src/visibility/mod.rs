use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::CandidateDecision;
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Visibility {
    #[default]
    Publicity,
    Privacy,
}

impl Layer for Visibility {
    type Layer = DomainLayer;
}

impl ValueObject for Visibility {}

impl From<CandidateDecision> for Visibility {
    fn from(candidate_decision: CandidateDecision) -> Self {
        match candidate_decision {
            CandidateDecision::Acceptance => Self::Publicity,
            CandidateDecision::Rejection => Self::Privacy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_accepted_window_is_public_and_a_rejected_window_is_private() {
        let candidate_decisions = [CandidateDecision::Acceptance, CandidateDecision::Rejection];

        let visibilities = candidate_decisions.map(Visibility::from);

        assert_eq!(visibilities, [Visibility::Publicity, Visibility::Privacy]);
    }
}

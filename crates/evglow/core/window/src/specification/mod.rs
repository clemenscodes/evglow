use crate::Window;
use crate::pattern::Pattern;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::specification::{CandidateDecision, Specification};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowSpecification<PatternType> {
    maybe_class_pattern: Option<PatternType>,
    maybe_title_pattern: Option<PatternType>,
}

impl<PatternType> Layer for WindowSpecification<PatternType> {
    type Layer = DomainLayer;
}

impl<PatternType: Pattern> WindowSpecification<PatternType> {
    fn decide_text(maybe_pattern: Option<&PatternType>, text: &str) -> CandidateDecision {
        maybe_pattern.map_or(CandidateDecision::Acceptance, |pattern| {
            pattern.decide_match(text)
        })
    }
}

impl<PatternType: Pattern> Specification<Window> for WindowSpecification<PatternType> {
    fn decide_acceptance(&self, window: &Window) -> CandidateDecision {
        let maybe_class_pattern = self.maybe_class_pattern.as_ref();
        let maybe_title_pattern = self.maybe_title_pattern.as_ref();
        let class_decision = Self::decide_text(maybe_class_pattern, window.window_class().text());
        let title_decision = Self::decide_text(maybe_title_pattern, window.window_title().text());
        class_decision & title_decision
    }
}

impl<PatternType> From<(Option<PatternType>, Option<PatternType>)>
    for WindowSpecification<PatternType>
{
    fn from(
        (maybe_class_pattern, maybe_title_pattern): (Option<PatternType>, Option<PatternType>),
    ) -> Self {
        Self {
            maybe_class_pattern,
            maybe_title_pattern,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pattern::tests::fixture::pattern_factory;
    use fixture::window_factory;

    mod fixture {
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
    fn a_window_is_accepted_where_both_patterns_match() {
        let class_pattern = Some(pattern_factory("gamescope"));
        let title_pattern = Some(pattern_factory("Counter-Strike 2"));
        let specification = WindowSpecification::from((class_pattern, title_pattern));
        let windows = [
            window_factory("gamescope", "Counter-Strike 2"),
            window_factory("gamescope", "Mail"),
            window_factory("firefox", "Counter-Strike 2"),
        ];

        let outcomes = windows.map(|window| specification.decide_acceptance(&window));

        let expectation = [
            CandidateDecision::Acceptance,
            CandidateDecision::Rejection,
            CandidateDecision::Rejection,
        ];
        assert_eq!(outcomes, expectation);
    }

    #[test]
    fn an_absent_pattern_accepts_every_text() {
        let title_pattern = Some(pattern_factory("Counter-Strike 2"));
        let specification = WindowSpecification::from((None, title_pattern));
        let window = window_factory("firefox", "Counter-Strike 2");

        let outcome = specification.decide_acceptance(&window);

        assert_eq!(outcome, CandidateDecision::Acceptance);
    }
}

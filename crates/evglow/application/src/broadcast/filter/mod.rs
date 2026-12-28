use crate::port::pattern::Pattern;
use crate::port::window_focus::record::WindowRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};
use evglow_core_keyboard::visibility::Visibility;
use evglow_core_window::WindowMatch;
use evglow_core_window::specification::WindowSpecification;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct WindowFilter<PatternType> {
    maybe_class_pattern: Option<PatternType>,
    maybe_title_pattern: Option<PatternType>,
}

impl<PatternType> Layer for WindowFilter<PatternType> {
    type Layer = ApplicationLayer;
}

impl<PatternType> WindowFilter<PatternType> {
    pub(crate) fn contains_pattern(&self) -> bool {
        self.maybe_class_pattern.is_some() || self.maybe_title_pattern.is_some()
    }
}

impl<PatternType: Pattern> WindowFilter<PatternType> {
    pub(crate) fn decide_visibility(&self, window_record: &WindowRecord) -> Visibility {
        let class = window_record.class();
        let title = window_record.title();
        let maybe_class_decision = Self::maybe_decision(self.maybe_class_pattern.as_ref(), class);
        let maybe_title_decision = Self::maybe_decision(self.maybe_title_pattern.as_ref(), title);
        let window_match = WindowMatch::from((maybe_class_decision, maybe_title_decision));
        let candidate_decision = WindowSpecification.decide_acceptance(&window_match);
        Visibility::from(candidate_decision)
    }

    fn maybe_decision(
        maybe_pattern: Option<&PatternType>,
        text: &str,
    ) -> Option<CandidateDecision> {
        maybe_pattern
            .map(|pattern| pattern.is_match(text))
            .map(CandidateDecision::from)
    }
}

impl<PatternType> From<(Option<PatternType>, Option<PatternType>)> for WindowFilter<PatternType> {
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
    use crate::port::pattern::tests::fixture::pattern_factory;
    use crate::port::window_focus::record::tests::fixture::window_factory;

    #[test]
    fn a_window_is_public_where_every_pattern_matches_its_text() {
        let class_pattern = Some(pattern_factory("gamescope"));
        let title_pattern = Some(pattern_factory("Counter-Strike 2"));
        let window_filter = WindowFilter::from((class_pattern, title_pattern));
        let window_records = [
            window_factory("gamescope", "Counter-Strike 2"),
            window_factory("gamescope", "Mail"),
            window_factory("Counter-Strike 2", "gamescope"),
        ];

        let visibilities = window_records
            .map(|window_record| window_filter.decide_visibility(&window_record));

        let expectation = [
            Visibility::Publicity,
            Visibility::Privacy,
            Visibility::Privacy,
        ];
        assert_eq!(visibilities, expectation);
    }
}

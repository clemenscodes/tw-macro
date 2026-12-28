mod error;

use crate::domain::band::vocabulary::BandVocabulary;
use crate::domain::tailwind_class::TailwindClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

pub use error::StateOverlayError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct StateOverlay {
    tailwind_classes: &'static [TailwindClass],
}

impl Layer for StateOverlay {
    type Layer = DomainLayer;
}

impl ValueObject for StateOverlay {}

impl StateOverlay {
    pub const fn new(tailwind_classes: &'static [TailwindClass]) -> Self {
        Self { tailwind_classes }
    }

    pub const fn try_validate(
        &self,
        band_vocabulary: &BandVocabulary,
    ) -> Result<(), StateOverlayError> {
        if band_vocabulary.contains_prefix(self.tailwind_classes) {
            return Err(StateOverlayError::BandPrefix);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::band::vocabulary::tests::fixture::band_vocabulary_factory;
    use crate::tw;

    #[test]
    fn an_overlay_admits_a_class_without_a_band() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["opacity-40"];
        let state_overlay = StateOverlay::new(TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = state_overlay.try_validate(&band_vocabulary);

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn an_overlay_with_the_prefix_of_a_band_is_an_error() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["mobile:opacity-40"];
        let state_overlay = StateOverlay::new(TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = state_overlay.try_validate(&band_vocabulary);

        assert_eq!(result, Err(StateOverlayError::BandPrefix));
    }
}

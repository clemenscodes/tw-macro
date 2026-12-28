mod error;

use crate::domain::band::Band;
use crate::domain::band::vocabulary::BandVocabulary;
use crate::domain::tailwind_class::TailwindClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

pub use error::BandEntryError;

const BASE: Band = Band::new("base");

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BandEntry {
    band: Band,
    tailwind_classes: &'static [TailwindClass],
}

impl Layer for BandEntry {
    type Layer = DomainLayer;
}

impl ValueObject for BandEntry {}

impl BandEntry {
    pub const fn new(band: Band, tailwind_classes: &'static [TailwindClass]) -> Self {
        Self {
            band,
            tailwind_classes,
        }
    }

    pub const fn try_validate(
        &self,
        band_vocabulary: &BandVocabulary,
    ) -> Result<(), BandEntryError> {
        if self.band.compare_name(&BASE) {
            return self.try_validate_base(band_vocabulary);
        }
        if !band_vocabulary.contains_band(&self.band) {
            return Err(BandEntryError::UnknownBand);
        }
        let mut index = 0;
        while index < self.tailwind_classes.len() {
            if !self.band.compare_prefix(&self.tailwind_classes[index]) {
                return Err(BandEntryError::PrefixAbsence);
            }
            index += 1;
        }
        Ok(())
    }

    const fn try_validate_base(
        &self,
        band_vocabulary: &BandVocabulary,
    ) -> Result<(), BandEntryError> {
        if band_vocabulary.contains_prefix(self.tailwind_classes) {
            return Err(BandEntryError::BasePrefix);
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
    fn a_base_entry_admits_variants() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["flex", "after:absolute"];
        let band_entry = BandEntry::new(BASE, TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = band_entry.try_validate(&band_vocabulary);

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn a_base_entry_with_the_prefix_of_a_band_is_an_error() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["mobile:flex"];
        let band_entry = BandEntry::new(BASE, TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = band_entry.try_validate(&band_vocabulary);

        assert_eq!(result, Err(BandEntryError::BasePrefix));
    }

    #[test]
    fn a_band_entry_admits_the_prefix_of_its_band() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["mobile:flex", "mobile:hidden"];
        let band = Band::new("mobile");
        let band_entry = BandEntry::new(band, TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = band_entry.try_validate(&band_vocabulary);

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn a_band_outside_the_vocabulary_is_an_error() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["moble:flex"];
        let band = Band::new("moble");
        let band_entry = BandEntry::new(band, TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = band_entry.try_validate(&band_vocabulary);

        assert_eq!(result, Err(BandEntryError::UnknownBand));
    }

    #[test]
    fn a_band_entry_without_the_prefix_of_its_band_is_an_error() {
        const TAILWIND_CLASSES: &[TailwindClass] = tw!["mobile:flex", "tablet:flex"];
        let band = Band::new("mobile");
        let band_entry = BandEntry::new(band, TAILWIND_CLASSES);
        let band_vocabulary = band_vocabulary_factory();

        let result = band_entry.try_validate(&band_vocabulary);

        assert_eq!(result, Err(BandEntryError::PrefixAbsence));
    }
}

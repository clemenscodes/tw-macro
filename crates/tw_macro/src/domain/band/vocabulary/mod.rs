use crate::domain::band::Band;
use crate::domain::tailwind_class::TailwindClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BandVocabulary {
    bands: &'static [Band],
}

impl Layer for BandVocabulary {
    type Layer = DomainLayer;
}

impl ValueObject for BandVocabulary {}

impl BandVocabulary {
    pub const fn new(bands: &'static [Band]) -> Self {
        Self { bands }
    }

    pub const fn contains_band(&self, band: &Band) -> bool {
        let mut index = 0;
        while index < self.bands.len() {
            if self.bands[index].compare_name(band) {
                return true;
            }
            index += 1;
        }
        false
    }

    pub const fn contains_prefix(&self, tailwind_classes: &[TailwindClass]) -> bool {
        let mut class_index = 0;
        while class_index < tailwind_classes.len() {
            let tailwind_class = &tailwind_classes[class_index];
            let mut band_index = 0;
            while band_index < self.bands.len() {
                if self.bands[band_index].compare_prefix(tailwind_class) {
                    return true;
                }
                band_index += 1;
            }
            class_index += 1;
        }
        false
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::tw;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn band_vocabulary_factory() -> BandVocabulary {
            const BANDS: &[Band] = &[Band::new("mobile"), Band::new("tablet")];
            BandVocabulary::new(BANDS)
        }
    }

    #[test]
    fn a_vocabulary_contains_only_its_bands() {
        let band_vocabulary = fixture::band_vocabulary_factory();
        let bands = ["tablet", "desktop"].map(Band::new);

        let names: Vec<&str> = bands
            .iter()
            .filter(|band| band_vocabulary.contains_band(band))
            .map(Band::name)
            .collect();

        assert_eq!(names, ["tablet"]);
    }

    #[test]
    fn a_variant_is_no_prefix_of_a_band() {
        let band_vocabulary = fixture::band_vocabulary_factory();
        let tailwind_classes: &[TailwindClass] = tw!["after:absolute", "hover:text-white"];

        let contains_prefix = band_vocabulary.contains_prefix(tailwind_classes);

        assert!(!contains_prefix);
    }

    #[test]
    fn a_vocabulary_contains_the_prefix_of_every_band() {
        let band_vocabulary = fixture::band_vocabulary_factory();
        let tailwind_classes: &[TailwindClass] = tw!["flex", "tablet:flex"];

        let contains_prefix = band_vocabulary.contains_prefix(tailwind_classes);

        assert!(contains_prefix);
    }
}

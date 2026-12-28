pub mod entry;
pub mod vocabulary;

use crate::domain::tailwind_class::TailwindClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Band {
    name: &'static str,
}

impl Layer for Band {
    type Layer = DomainLayer;
}

impl ValueObject for Band {}

impl Band {
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }

    pub const fn compare_prefix(&self, tailwind_class: &TailwindClass) -> bool {
        let utility = tailwind_class.utility();
        let length = self.name.len();
        let Some((prefix, remainder)) = utility.split_at_checked(length) else {
            return false;
        };
        prefix.eq_ignore_ascii_case(self.name) && matches!(remainder.as_bytes(), [b':', ..])
    }

    pub const fn compare_name(&self, band: &Self) -> bool {
        let name_bytes = self.name.as_bytes();
        let band_bytes = band.name.as_bytes();
        if name_bytes.len() != band_bytes.len() {
            return false;
        }
        let mut index = 0;
        while index < name_bytes.len() {
            if name_bytes[index] != band_bytes[index] {
                return false;
            }
            index += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw;

    #[test]
    fn a_band_is_the_prefix_of_a_utility_in_front_of_a_colon() {
        let band = Band::new("mobile");
        let tailwind_classes: &[TailwindClass] = tw![
            "mobile:flex",
            "flex",
            "mobiles:flex",
            "tablet:flex",
            "mobile"
        ];

        let classes: Vec<&TailwindClass> = tailwind_classes
            .iter()
            .filter(|tailwind_class| band.compare_prefix(tailwind_class))
            .collect();

        let expectation = TailwindClass::new("mobile:flex");
        assert_eq!(classes, [&expectation]);
        assert_eq!(band.name(), "mobile");
    }

    #[test]
    fn two_bands_are_the_same_only_with_the_same_name() {
        let band = Band::new("mobile");
        let bands = ["mobile", "mobil", "tablet"].map(Band::new);

        let names: Vec<&str> = bands
            .iter()
            .filter(|entry| band.compare_name(entry))
            .map(Band::name)
            .collect();

        assert_eq!(names, ["mobile"]);
    }
}

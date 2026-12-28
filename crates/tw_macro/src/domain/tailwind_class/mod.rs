use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct TailwindClass {
    utility: &'static str,
}

impl Layer for TailwindClass {
    type Layer = DomainLayer;
}

impl ValueObject for TailwindClass {}

impl TailwindClass {
    pub const fn new(utility: &'static str) -> Self {
        Self { utility }
    }

    pub const fn utility(&self) -> &'static str {
        self.utility
    }
}

#[macro_export]
macro_rules! tw {
    ($($utility:literal),* $(,)?) => {
        &[$($crate::TailwindClass::new($utility)),*]
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_macro_wraps_every_utility_in_order() {
        let tailwind_classes: &[TailwindClass] = tw!["flex", "relative"];

        let utilities: Vec<&str> = tailwind_classes
            .iter()
            .map(TailwindClass::utility)
            .collect();

        assert_eq!(utilities, ["flex", "relative"]);
    }
}

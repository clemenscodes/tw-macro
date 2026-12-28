use crate::domain::class_list::text::ClassText;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Directory {
    name: &'static str,
}

impl Layer for Directory {
    type Layer = DomainLayer;
}

impl ValueObject for Directory {}

impl Directory {
    pub(super) const fn new(name: &'static str) -> Self {
        Self { name }
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }

    pub const fn length(&self) -> usize {
        self.name.len()
    }

    pub const fn compute_identity<const LENGTH: usize>(&self) -> ClassText<LENGTH> {
        let name_bytes = self.name.as_bytes();
        let mut bytes = [0; LENGTH];
        let mut index = 0;
        while index < LENGTH {
            let byte = name_bytes[index];
            bytes[index] = if byte == b'_' { b'-' } else { byte };
            index += 1;
        }
        ClassText::new(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_identity_has_a_hyphen_for_every_underscore() {
        const DIRECTORY: Directory = Directory::new("help_top_row");
        const LENGTH: usize = DIRECTORY.length();

        let length = DIRECTORY.length();
        let class_text: ClassText<LENGTH> = DIRECTORY.compute_identity();

        let expectation = ClassText::new(*b"help-top-row");
        assert!(class_text == expectation);
        assert_eq!(length, 12);
        assert_eq!(DIRECTORY.name(), "help_top_row");
    }
}

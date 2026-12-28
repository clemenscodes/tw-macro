mod error;

use crate::domain::class_list::ClassList;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

pub use error::ClassTextError;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ClassText<const LENGTH: usize> {
    bytes: [u8; LENGTH],
}

impl<const LENGTH: usize> Layer for ClassText<LENGTH> {
    type Layer = DomainLayer;
}

impl<const LENGTH: usize> ValueObject for ClassText<LENGTH> {}

impl<const LENGTH: usize> ClassText<LENGTH> {
    pub(crate) const fn new(bytes: [u8; LENGTH]) -> Self {
        Self { bytes }
    }

    pub(super) const fn replace_bytes(self, offset: usize, text: &str) -> Self {
        let text_bytes = text.as_bytes();
        let mut bytes = self.bytes;
        let mut index = 0;
        while index < text_bytes.len() {
            bytes[offset + index] = text_bytes[index];
            index += 1;
        }
        Self { bytes }
    }

    pub const fn try_convert_class_list(&'static self) -> Result<ClassList, ClassTextError> {
        match core::str::from_utf8(&self.bytes) {
            Ok(text) => Ok(ClassList::new(text)),
            Err(_) => Err(ClassTextError::Encoding),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_becomes_a_class_list() {
        const CLASS_TEXT: ClassText<6> = ClassText::new(*b"header");

        let result = CLASS_TEXT.try_convert_class_list();

        let text = result.map(|class_list| class_list.text());
        assert_eq!(text, Ok("header"));
    }

    #[test]
    fn a_text_in_another_encoding_is_an_error() {
        const CLASS_TEXT: ClassText<1> = ClassText::new([0xFF]);

        let result = CLASS_TEXT.try_convert_class_list();

        let text = result.map(|class_list| class_list.text());
        assert_eq!(text, Err(ClassTextError::Encoding));
    }
}

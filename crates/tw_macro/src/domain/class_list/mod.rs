pub mod assembly;
pub mod text;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ClassList {
    text: &'static str,
}

impl Layer for ClassList {
    type Layer = DomainLayer;
}

impl ValueObject for ClassList {}

impl ClassList {
    const fn new(text: &'static str) -> Self {
        Self { text }
    }

    pub(crate) const fn text(&self) -> &'static str {
        self.text
    }
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::domain::class_list::ClassList;

        pub(crate) fn class_list_factory() -> ClassList {
            ClassList::new("header flex")
        }
    }
}

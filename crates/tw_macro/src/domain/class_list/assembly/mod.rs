use crate::domain::class_list::ClassList;
use crate::domain::class_list::text::ClassText;
use crate::domain::tailwind_class::TailwindClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ClassAssembly {
    class_list: ClassList,
    additions: &'static [&'static [TailwindClass]],
}

impl Layer for ClassAssembly {
    type Layer = DomainLayer;
}

impl ValueObject for ClassAssembly {}

impl ClassAssembly {
    pub const fn new(
        class_list: ClassList,
        additions: &'static [&'static [TailwindClass]],
    ) -> Self {
        Self {
            class_list,
            additions,
        }
    }

    pub const fn compute_length(&self) -> usize {
        let mut length = self.class_list.text().len();
        let mut addition_index = 0;
        while addition_index < self.additions.len() {
            let tailwind_classes = self.additions[addition_index];
            let mut class_index = 0;
            while class_index < tailwind_classes.len() {
                length += 1 + tailwind_classes[class_index].utility().len();
                class_index += 1;
            }
            addition_index += 1;
        }
        length
    }

    pub const fn join_text<const LENGTH: usize>(&self) -> ClassText<LENGTH> {
        let mut class_text = ClassText::new([0; LENGTH]).replace_bytes(0, self.class_list.text());
        let mut offset = self.class_list.text().len();
        let mut addition_index = 0;
        while addition_index < self.additions.len() {
            let tailwind_classes = self.additions[addition_index];
            let mut class_index = 0;
            while class_index < tailwind_classes.len() {
                let utility = tailwind_classes[class_index].utility();
                let utility_offset = offset + 1;
                class_text = class_text.replace_bytes(offset, " ");
                class_text = class_text.replace_bytes(utility_offset, utility);
                offset = utility_offset + utility.len();
                class_index += 1;
            }
            addition_index += 1;
        }
        class_text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::class_list::tests::fixture::class_list_factory;
    use crate::tw;

    #[test]
    fn an_assembly_separates_every_utility_by_a_space() {
        const ADDITIONS: &[&[TailwindClass]] = &[tw!["relative"], tw![], tw!["mobile:flex"]];
        let class_list = class_list_factory();
        let class_assembly = ClassAssembly::new(class_list, ADDITIONS);

        let length = class_assembly.compute_length();
        let class_text: ClassText<32> = class_assembly.join_text();

        let expectation = ClassText::new(*b"header flex relative mobile:flex");
        assert_eq!(length, 32);
        assert!(class_text == expectation);
    }
}

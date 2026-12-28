mod error;

use crate::domain::module_path::directory::Directory;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

pub use error::ComponentNameError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ComponentName {
    text: &'static str,
}

impl Layer for ComponentName {
    type Layer = DomainLayer;
}

impl ValueObject for ComponentName {}

impl ComponentName {
    pub const fn new(text: &'static str) -> Self {
        Self { text }
    }

    pub const fn try_compare_directory(
        &self,
        directory: &Directory,
    ) -> Result<(), ComponentNameError> {
        let directory_bytes = directory.name().as_bytes();
        let mut remainder = self.text.as_bytes();
        let mut word_start = true;
        let mut index = 0;
        while index < directory_bytes.len() {
            let byte = directory_bytes[index];
            index += 1;
            if byte == b'_' {
                word_start = true;
                continue;
            }
            let expectation = if word_start {
                byte.to_ascii_uppercase()
            } else {
                byte
            };
            word_start = false;
            remainder = match remainder {
                [letter, letters @ ..] if *letter == expectation => letters,
                [] | [..] => return Err(ComponentNameError::DirectoryDifference),
            };
        }
        if !remainder.is_empty() {
            return Err(ComponentNameError::DirectoryDifference);
        }
        Ok(())
    }
}

#[macro_export]
macro_rules! assert_component {
    ($component:ident) => {
        const _: () = {
            let component_name = $crate::component_name::ComponentName::new(::core::stringify!(
                $component
            ));
            let module_path = $crate::module_path::ModulePath::new(::core::module_path!());
            let directory = module_path.parse_directory();
            $crate::unwrap_constant!(component_name.try_compare_directory(&directory))
        };
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::module_path::ModulePath;

    mod module_path {
        assert_component!(ModulePath);
    }

    #[test]
    fn a_component_has_the_name_of_its_directory() {
        let component_name = ComponentName::new("HelpTopRow");
        let directory = ModulePath::new("website::help_top_row").parse_directory();

        let result = component_name.try_compare_directory(&directory);

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn a_different_name_is_an_error() {
        let component_names = ["HelpToprow", "HelpTop", "HelpTopRows", "Header"]
            .map(ComponentName::new);
        let directory = ModulePath::new("website::help_top_row").parse_directory();

        let results = component_names
            .map(|component_name| component_name.try_compare_directory(&directory));

        let expectation = [Err(ComponentNameError::DirectoryDifference); 4];
        assert_eq!(results, expectation);
    }
}

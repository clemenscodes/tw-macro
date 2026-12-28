pub mod directory;
mod error;

use crate::domain::module_path::directory::Directory;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

pub use error::ModulePathError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ModulePath {
    text: &'static str,
}

impl Layer for ModulePath {
    type Layer = DomainLayer;
}

impl ValueObject for ModulePath {}

impl ModulePath {
    pub const fn new(text: &'static str) -> Self {
        Self { text }
    }

    pub const fn parse_directory(&self) -> Directory {
        let bytes = self.text.as_bytes();
        let mut offset = bytes.len();
        while offset > 0 && bytes[offset - 1] != b':' {
            offset -= 1;
        }
        let (_, name) = self.text.split_at(offset);
        Directory::new(name)
    }

    pub const fn try_parse_component(&self) -> Result<Self, ModulePathError> {
        let bytes = self.text.as_bytes();
        let Some((_, suffix)) = bytes.split_last_chunk() else {
            return Err(ModulePathError::StyleAbsence);
        };
        if !matches!(suffix, b"::style") {
            return Err(ModulePathError::StyleAbsence);
        }
        let length = bytes.len() - suffix.len();
        let (text, _) = self.text.split_at(length);
        Ok(Self { text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directory_is_the_end_of_the_path() {
        let module_paths = ["website::help_top_row", "website"].map(ModulePath::new);

        let directories = module_paths.map(|module_path| module_path.parse_directory());

        let expectation = ["help_top_row", "website"].map(Directory::new);
        assert_eq!(directories, expectation);
    }

    #[test]
    fn the_component_is_the_parent_of_its_style() {
        let module_path = ModulePath::new("website::header::style");

        let result = module_path.try_parse_component();

        let expectation = ModulePath::new("website::header");
        assert_eq!(result, Ok(expectation));
    }

    #[test]
    fn a_path_without_a_style_is_an_error() {
        let module_paths = ["website::header", "style"].map(ModulePath::new);

        let results = module_paths.map(|module_path| module_path.try_parse_component());

        let expectation = [Err(ModulePathError::StyleAbsence); 2];
        assert_eq!(results, expectation);
    }
}

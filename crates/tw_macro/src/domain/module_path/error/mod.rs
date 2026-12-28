use core::error::Error;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ModulePathError {
    StyleAbsence,
}

impl Layer for ModulePathError {
    type Layer = DomainLayer;
}

impl ModulePathError {
    pub const fn description(&self) -> &'static str {
        match self {
            Self::StyleAbsence => "classes! is not called from the module style of a component",
        }
    }
}

impl fmt::Display for ModulePathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self.description();
        formatter.write_str(description)
    }
}

impl Error for ModulePathError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_displays_its_description() {
        let errors = [ModulePathError::StyleAbsence];

        let texts = errors.map(|error| error.to_string());

        let expectation = ["classes! is not called from the module style of a component"];
        assert_eq!(texts, expectation);
    }
}

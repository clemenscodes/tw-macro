use core::error::Error;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ComponentNameError {
    DirectoryDifference,
}

impl Layer for ComponentNameError {
    type Layer = DomainLayer;
}

impl ComponentNameError {
    pub const fn description(&self) -> &'static str {
        match self {
            Self::DirectoryDifference => "the name of a component differs from its directory",
        }
    }
}

impl fmt::Display for ComponentNameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self.description();
        formatter.write_str(description)
    }
}

impl Error for ComponentNameError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_displays_its_description() {
        let errors = [ComponentNameError::DirectoryDifference];

        let texts = errors.map(|error| error.to_string());

        let expectation = ["the name of a component differs from its directory"];
        assert_eq!(texts, expectation);
    }
}

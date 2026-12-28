use core::error::Error;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ClassTextError {
    Encoding,
}

impl Layer for ClassTextError {
    type Layer = DomainLayer;
}

impl ClassTextError {
    pub const fn description(&self) -> &'static str {
        match self {
            Self::Encoding => "the text of a class list is not encoded in UTF-8",
        }
    }
}

impl fmt::Display for ClassTextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self.description();
        formatter.write_str(description)
    }
}

impl Error for ClassTextError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_displays_its_description() {
        let errors = [ClassTextError::Encoding];

        let texts = errors.map(|error| error.to_string());

        let expectation = ["the text of a class list is not encoded in UTF-8"];
        assert_eq!(texts, expectation);
    }
}

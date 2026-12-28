use core::error::Error;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum BandEntryError {
    BasePrefix,
    PrefixAbsence,
    UnknownBand,
}

impl Layer for BandEntryError {
    type Layer = DomainLayer;
}

impl BandEntryError {
    pub const fn description(&self) -> &'static str {
        match self {
            Self::BasePrefix => "a base class has the prefix of a responsive band",
            Self::PrefixAbsence => "a class does not have the prefix of its band",
            Self::UnknownBand => "the key of a class list is no band of the vocabulary",
        }
    }
}

impl fmt::Display for BandEntryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self.description();
        formatter.write_str(description)
    }
}

impl Error for BandEntryError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_displays_its_description() {
        let errors = [
            BandEntryError::BasePrefix,
            BandEntryError::PrefixAbsence,
            BandEntryError::UnknownBand,
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "a base class has the prefix of a responsive band",
            "a class does not have the prefix of its band",
            "the key of a class list is no band of the vocabulary",
        ];
        assert_eq!(texts, expectation);
    }
}

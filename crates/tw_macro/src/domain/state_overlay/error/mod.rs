use core::error::Error;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum StateOverlayError {
    BandPrefix,
}

impl Layer for StateOverlayError {
    type Layer = DomainLayer;
}

impl StateOverlayError {
    pub const fn description(&self) -> &'static str {
        match self {
            Self::BandPrefix => "the overlay of a state has the prefix of a responsive band",
        }
    }
}

impl fmt::Display for StateOverlayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self.description();
        formatter.write_str(description)
    }
}

impl Error for StateOverlayError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_displays_its_description() {
        let errors = [StateOverlayError::BandPrefix];

        let texts = errors.map(|error| error.to_string());

        let expectation = ["the overlay of a state has the prefix of a responsive band"];
        assert_eq!(texts, expectation);
    }
}

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementIdentifier {
    text: String,
}

impl Layer for ElementIdentifier {
    type Layer = ApplicationLayer;
}

impl ElementIdentifier {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for ElementIdentifier {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for ElementIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identifier_contains_and_reads_as_its_text() {
        let text = String::from("file");

        let element_identifier = ElementIdentifier::from(text);

        assert_eq!(element_identifier.text(), "file");
        assert_eq!(element_identifier.to_string(), "file");
    }
}

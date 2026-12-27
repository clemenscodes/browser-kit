use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileName {
    text: String,
}

impl Layer for FileName {
    type Layer = DomainLayer;
}

impl ValueObject for FileName {}

impl FileName {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for FileName {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for FileName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_contains_and_reads_as_its_text() {
        let text = String::from("history.txt");

        let file_name = FileName::from(text);

        assert_eq!(file_name.text(), "history.txt");
        assert_eq!(file_name.to_string(), "history.txt");
    }
}

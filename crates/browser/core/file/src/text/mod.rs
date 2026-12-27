use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileText {
    text: String,
}

impl Layer for FileText {
    type Layer = DomainLayer;
}

impl ValueObject for FileText {}

impl FileText {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for FileText {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for FileText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_contains_and_reads_as_its_text() {
        let text = String::from("history");

        let file_text = FileText::from(text);

        assert_eq!(file_text.text(), "history");
        assert_eq!(file_text.to_string(), "history");
    }
}

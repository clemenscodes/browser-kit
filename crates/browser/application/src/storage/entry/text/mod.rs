use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryText {
    text: String,
}

impl Layer for EntryText {
    type Layer = ApplicationLayer;
}

impl EntryText {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for EntryText {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for EntryText {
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

        let entry_text = EntryText::from(text);

        assert_eq!(entry_text.text(), "history");
        assert_eq!(entry_text.to_string(), "history");
    }
}

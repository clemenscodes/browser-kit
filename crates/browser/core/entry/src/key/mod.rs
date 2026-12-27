use domain_driven_design_core::identifier::Identifier;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryKey {
    text: String,
}

impl Layer for EntryKey {
    type Layer = DomainLayer;
}

impl ValueObject for EntryKey {}

impl Identifier for EntryKey {}

impl EntryKey {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for EntryKey {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for EntryKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_contains_and_reads_as_its_text() {
        let text = String::from("history");

        let entry_key = EntryKey::from(text);

        assert_eq!(entry_key.text(), "history");
        assert_eq!(entry_key.to_string(), "history");
    }
}

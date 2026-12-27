use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaType {
    text: String,
}

impl Layer for MediaType {
    type Layer = DomainLayer;
}

impl ValueObject for MediaType {}

impl Default for MediaType {
    fn default() -> Self {
        let text = String::from("text/plain;charset=utf-8");
        Self { text }
    }
}

impl MediaType {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for MediaType {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for MediaType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_media_type_contains_and_reads_as_its_text() {
        let text = String::from("text/csv");

        let media_type = MediaType::from(text);

        assert_eq!(media_type.text(), "text/csv");
        assert_eq!(media_type.to_string(), "text/csv");
    }

    #[test]
    fn the_default_media_type_is_plain_text() {
        let media_type = MediaType::default();

        assert_eq!(media_type.text(), "text/plain;charset=utf-8");
    }
}

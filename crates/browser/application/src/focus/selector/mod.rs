use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Selector {
    text: String,
}

impl Layer for Selector {
    type Layer = ApplicationLayer;
}

impl Selector {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for Selector {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selector_contains_and_reads_as_its_text() {
        let text = String::from("button");

        let selector = Selector::from(text);

        assert_eq!(selector.text(), "button");
        assert_eq!(selector.to_string(), "button");
    }
}

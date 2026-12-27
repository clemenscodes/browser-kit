use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Exception {
    text: String,
}

impl Layer for Exception {
    type Layer = DomainLayer;
}

impl ValueObject for Exception {}

impl<BrowserValue: fmt::Debug> From<&BrowserValue> for Exception {
    fn from(browser_value: &BrowserValue) -> Self {
        let text = format!("{browser_value:?}");
        Self { text }
    }
}

impl fmt::Display for Exception {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exception_reads_as_the_value_the_browser_threw() {
        let browser_value = "QuotaExceededError";

        let exception = Exception::from(&browser_value);

        assert_eq!(exception.to_string(), r#""QuotaExceededError""#);
    }
}

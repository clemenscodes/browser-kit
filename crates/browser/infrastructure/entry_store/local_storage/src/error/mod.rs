use browser_application::exception::Exception;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use wasm_bindgen::JsValue;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntryStoreError {
    StorageAbsence,
    Exception { exception: Exception },
}

impl Layer for EntryStoreError {
    type Layer = InfrastructureLayer;
}

impl From<JsValue> for EntryStoreError {
    fn from(browser_value: JsValue) -> Self {
        let exception = Exception::from(&browser_value);
        Self::Exception { exception }
    }
}

impl fmt::Display for EntryStoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StorageAbsence => write!(formatter, "the page has no local storage"),
            Self::Exception { exception } => {
                write!(formatter, "the browser threw {exception}")
            }
        }
    }
}

impl core::error::Error for EntryStoreError {}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn an_absence_names_what_the_page_lacks() {
        let error = EntryStoreError::StorageAbsence;

        let text = error.to_string();

        assert_eq!(text, "the page has no local storage");
    }

    #[wasm_bindgen_test]
    fn a_value_the_browser_threw_becomes_an_exception() {
        let browser_value = JsValue::from("QuotaExceededError");
        let exception = Exception::from(&browser_value);

        let error = EntryStoreError::from(browser_value);

        let text = error.to_string();
        assert_eq!(text, format!("the browser threw {exception}"));
    }
}

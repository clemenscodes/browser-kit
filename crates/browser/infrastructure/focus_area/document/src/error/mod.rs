use browser_application::exception::Exception;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use wasm_bindgen::JsValue;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FocusAreaError {
    DocumentAbsence,
    Exception { exception: Exception },
}

impl Layer for FocusAreaError {
    type Layer = InfrastructureLayer;
}

impl From<JsValue> for FocusAreaError {
    fn from(browser_value: JsValue) -> Self {
        let exception = Exception::from(&browser_value);
        Self::Exception { exception }
    }
}

impl fmt::Display for FocusAreaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentAbsence => write!(formatter, "the page has no document"),
            Self::Exception { exception } => {
                write!(formatter, "the browser threw {exception}")
            }
        }
    }
}

impl core::error::Error for FocusAreaError {}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn an_absence_names_what_the_page_lacks() {
        let error = FocusAreaError::DocumentAbsence;

        let text = error.to_string();

        assert_eq!(text, "the page has no document");
    }

    #[wasm_bindgen_test]
    fn a_value_the_browser_threw_becomes_an_exception() {
        let browser_value = JsValue::from("QuotaExceededError");
        let exception = Exception::from(&browser_value);

        let error = FocusAreaError::from(browser_value);

        let text = error.to_string();
        assert_eq!(text, format!("the browser threw {exception}"));
    }
}

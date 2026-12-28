use browser_application::file_picker::element_identifier::ElementIdentifier;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FilePickerError {
    DocumentAbsence,
    InputElementAbsence {
        element_identifier: ElementIdentifier,
    },
}

impl Layer for FilePickerError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for FilePickerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentAbsence => write!(formatter, "the page has no document"),
            Self::InputElementAbsence { element_identifier } => {
                write!(
                    formatter,
                    "the document has no input element with the identifier {element_identifier}"
                )
            }
        }
    }
}

impl core::error::Error for FilePickerError {}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn an_absence_of_the_document_names_the_page() {
        let error = FilePickerError::DocumentAbsence;

        let text = error.to_string();

        assert_eq!(text, "the page has no document");
    }

    #[wasm_bindgen_test]
    fn an_absence_of_the_input_element_names_its_identifier() {
        let element_identifier = ElementIdentifier::from(String::from("file"));
        let error = FilePickerError::InputElementAbsence { element_identifier };

        let text = error.to_string();

        let expectation = "the document has no input element with the identifier file";
        assert_eq!(text, expectation);
    }
}

#![cfg(target_arch = "wasm32")]

mod error;

pub use error::FilePickerError;

use browser_application::file_picker;
use browser_application::file_picker::element_identifier::ElementIdentifier;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlInputElement, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilePicker {
    document: Document,
}

impl Layer for FilePicker {
    type Layer = InfrastructureLayer;
}

impl Adapter for FilePicker {}

impl Port for FilePicker {}

impl DrivenPort for FilePicker {}

impl TryFrom<()> for FilePicker {
    type Error = FilePickerError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let maybe_window = web_sys::window();
        Self::try_from(maybe_window)
    }
}

impl TryFrom<Option<Window>> for FilePicker {
    type Error = FilePickerError;

    fn try_from(maybe_window: Option<Window>) -> Result<Self, Self::Error> {
        maybe_window
            .and_then(|window| window.document())
            .map(|document| Self { document })
            .ok_or(FilePickerError::DocumentAbsence)
    }
}

impl file_picker::FilePicker for FilePicker {
    type FilePickerError = FilePickerError;

    fn try_open_file_picker(
        &self,
        element_identifier: &ElementIdentifier,
    ) -> Result<(), Self::FilePickerError> {
        let maybe_element = self
            .document
            .get_element_by_id(element_identifier.text())
            .map(Element::dyn_into::<HtmlInputElement>);
        match maybe_element {
            Some(Ok(input_element)) => {
                input_element.set_value("");
                input_element.click();
                Ok(())
            }
            Some(Err(_)) | None => {
                let element_identifier = element_identifier.clone();
                Err(FilePickerError::InputElementAbsence { element_identifier })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_application::file_picker::FilePicker as FilePickerPort;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    mod fixture {
        use super::*;

        pub(super) fn input_element_factory(element_name: &str, text: &str) -> Element {
            let document = web_sys::window().unwrap().document().unwrap();
            let element = document.create_element(element_name).unwrap();
            element.set_id(text);
            document.body().unwrap().append_child(&element).unwrap();
            element
        }
    }

    #[wasm_bindgen_test]
    fn the_file_picker_clears_and_clicks_its_input_element() {
        let element = fixture::input_element_factory("input", "file");
        let input_element: HtmlInputElement = element.unchecked_into();
        input_element.set_value("history.txt");
        let text = r#"
            document.getElementById("file").onclick = () => { globalThis.file = "click"; };
        "#;
        js_sys::eval(text).unwrap();
        let file_picker = FilePicker::try_from(()).unwrap();
        let element_identifier = ElementIdentifier::from(String::from("file"));

        file_picker
            .try_open_file_picker(&element_identifier)
            .unwrap();

        let click_value = js_sys::eval("globalThis.file").unwrap();
        assert_eq!(click_value.as_string().unwrap(), "click");
        assert_eq!(input_element.value(), "");
    }

    #[wasm_bindgen_test]
    fn an_identifier_without_an_element_is_an_error() {
        let file_picker = FilePicker::try_from(()).unwrap();
        let element_identifier = ElementIdentifier::from(String::from("absence"));

        let outcome = file_picker.try_open_file_picker(&element_identifier);

        assert_eq!(
            outcome,
            Err(FilePickerError::InputElementAbsence { element_identifier })
        );
    }

    #[wasm_bindgen_test]
    fn an_element_that_is_no_input_element_is_an_error() {
        fixture::input_element_factory("button", "button");
        let file_picker = FilePicker::try_from(()).unwrap();
        let element_identifier = ElementIdentifier::from(String::from("button"));

        let outcome = file_picker.try_open_file_picker(&element_identifier);

        assert_eq!(
            outcome,
            Err(FilePickerError::InputElementAbsence { element_identifier })
        );
    }

    #[wasm_bindgen_test]
    fn a_page_without_a_window_is_an_error() {
        let maybe_window = None;

        let file_picker = FilePicker::try_from(maybe_window);

        assert_eq!(file_picker, Err(FilePickerError::DocumentAbsence));
    }
}

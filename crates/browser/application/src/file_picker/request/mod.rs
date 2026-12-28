use crate::file_picker::element_identifier::ElementIdentifier;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FilePickerRequest {
    element_identifier: ElementIdentifier,
}

impl Layer for FilePickerRequest {
    type Layer = ApplicationLayer;
}

impl FilePickerRequest {
    pub(crate) fn element_identifier(&self) -> &ElementIdentifier {
        &self.element_identifier
    }
}

impl From<String> for FilePickerRequest {
    fn from(text: String) -> Self {
        let element_identifier = ElementIdentifier::from(text);
        Self { element_identifier }
    }
}

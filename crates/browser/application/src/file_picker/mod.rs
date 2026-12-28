pub mod element_identifier;
pub mod request;
pub mod service;

use domain_driven_design_application::port::DrivenPort;
use element_identifier::ElementIdentifier;

pub trait FilePicker: DrivenPort {
    type FilePickerError;

    fn try_open_file_picker(
        &self,
        element_identifier: &ElementIdentifier,
    ) -> Result<(), Self::FilePickerError>;
}

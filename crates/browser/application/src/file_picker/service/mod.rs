use crate::file_picker::FilePicker;
use crate::file_picker::request::FilePickerRequest;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FilePickerService<FilePickerType> {
    file_picker: FilePickerType,
}

impl<FilePickerType> Layer for FilePickerService<FilePickerType> {
    type Layer = ApplicationLayer;
}

impl<FilePickerType> ApplicationService for FilePickerService<FilePickerType> {}

impl<FilePickerType: FilePicker> From<FilePickerType> for FilePickerService<FilePickerType> {
    fn from(file_picker: FilePickerType) -> Self {
        Self { file_picker }
    }
}

impl<FilePickerType: FilePicker> SynchronousCommandHandler<FilePickerRequest>
    for FilePickerService<FilePickerType>
{
    type Outcome = Result<(), FilePickerType::FilePickerError>;

    fn dispatch_command(&self, file_picker_request: FilePickerRequest) -> Self::Outcome {
        let element_identifier = file_picker_request.element_identifier();
        self.file_picker.try_open_file_picker(element_identifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_picker::element_identifier::ElementIdentifier;

    mod fixture {
        use super::*;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::InfrastructureLayer;
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Debug)]
        pub(super) struct FilePicker;

        impl Layer for FilePicker {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for FilePicker {}

        impl Port for FilePicker {}

        impl DrivenPort for FilePicker {}

        impl super::FilePicker for FilePicker {
            type FilePickerError = ElementIdentifier;

            fn try_open_file_picker(
                &self,
                element_identifier: &ElementIdentifier,
            ) -> Result<(), Self::FilePickerError> {
                Err(element_identifier.clone())
            }
        }
    }

    #[test]
    fn a_request_opens_the_file_picker_of_its_element() {
        let file_picker_service = FilePickerService::from(fixture::FilePicker);
        let file_picker_request = FilePickerRequest::from(String::from("file"));

        let outcome = file_picker_service.dispatch_command(file_picker_request);

        let element_identifier = ElementIdentifier::from(String::from("file"));
        assert_eq!(outcome, Err(element_identifier));
    }
}

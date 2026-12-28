pub mod downloader;
pub mod file;

mod request;

pub use request::DownloadRequest;

use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use downloader::Downloader;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DownloadService<DownloaderType> {
    downloader: DownloaderType,
}

impl<DownloaderType> Layer for DownloadService<DownloaderType> {
    type Layer = ApplicationLayer;
}

impl<DownloaderType> ApplicationService for DownloadService<DownloaderType> {}

impl<DownloaderType: Downloader> From<DownloaderType> for DownloadService<DownloaderType> {
    fn from(downloader: DownloaderType) -> Self {
        Self { downloader }
    }
}

impl<DownloaderType: Downloader> SynchronousCommandHandler<DownloadRequest>
    for DownloadService<DownloaderType>
{
    type Outcome = Result<(), DownloaderType::DownloaderError>;

    fn dispatch_command(&self, download_request: DownloadRequest) -> Self::Outcome {
        let file = download_request.file();
        self.downloader.try_download_file(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::file::media_type::MediaType;

    mod fixture {
        use crate::download::file::File;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Debug)]
        pub(super) struct Downloader;

        impl Layer for Downloader {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Downloader {}

        impl Port for Downloader {}

        impl DrivenPort for Downloader {}

        impl super::super::Downloader for Downloader {
            type DownloaderError = File;

            fn try_download_file(&self, file: &File) -> Result<(), Self::DownloaderError> {
                Err(file.clone())
            }
        }
    }

    #[test]
    fn a_download_without_a_media_type_reaches_the_downloader_as_plain_text() {
        let download_service = DownloadService::from(fixture::Downloader);
        let name = String::from("history.txt");
        let text = String::from("history");
        let download_request = DownloadRequest::from((name, text));

        let outcome = download_service.dispatch_command(download_request);

        let file = outcome.unwrap_err();
        assert_eq!(file.file_name().text(), "history.txt");
        assert_eq!(file.media_type(), &MediaType::default());
        assert_eq!(file.file_text().text(), "history");
    }

    #[test]
    fn a_download_reaches_the_downloader_with_its_media_type() {
        let download_service = DownloadService::from(fixture::Downloader);
        let name = String::from("history.csv");
        let media_type_text = String::from("text/csv");
        let text = String::from("history");
        let download_request = DownloadRequest::from((name, media_type_text, text));

        let outcome = download_service.dispatch_command(download_request);

        let file = outcome.unwrap_err();
        assert_eq!(file.media_type().text(), "text/csv");
    }
}

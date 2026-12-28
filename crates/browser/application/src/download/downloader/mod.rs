use crate::download::file::File;
use domain_driven_design_application::port::DrivenPort;

pub trait Downloader: DrivenPort {
    type DownloaderError;

    fn try_download_file(&self, file: &File) -> Result<(), Self::DownloaderError>;
}

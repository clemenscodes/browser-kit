use crate::download::file::File;
use crate::download::file::media_type::MediaType;
use crate::download::file::name::FileName;
use crate::download::file::text::FileText;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DownloadRequest {
    file: File,
}

impl Layer for DownloadRequest {
    type Layer = ApplicationLayer;
}

impl DownloadRequest {
    pub(crate) fn file(&self) -> &File {
        &self.file
    }
}

impl From<(String, String)> for DownloadRequest {
    fn from((name, text): (String, String)) -> Self {
        let file_name = FileName::from(name);
        let media_type = MediaType::default();
        let file_text = FileText::from(text);
        let file = File::from((file_name, media_type, file_text));
        Self { file }
    }
}

impl From<(String, String, String)> for DownloadRequest {
    fn from((name, media_type_text, text): (String, String, String)) -> Self {
        let file_name = FileName::from(name);
        let media_type = MediaType::from(media_type_text);
        let file_text = FileText::from(text);
        let file = File::from((file_name, media_type, file_text));
        Self { file }
    }
}

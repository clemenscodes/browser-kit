pub mod media_type;
pub mod name;
pub mod text;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use media_type::MediaType;
use name::FileName;
use text::FileText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct File {
    file_name: FileName,
    media_type: MediaType,
    file_text: FileText,
}

impl Layer for File {
    type Layer = ApplicationLayer;
}

impl File {
    pub fn file_name(&self) -> &FileName {
        &self.file_name
    }

    pub fn media_type(&self) -> &MediaType {
        &self.media_type
    }

    pub fn file_text(&self) -> &FileText {
        &self.file_text
    }
}

impl From<(FileName, MediaType, FileText)> for File {
    fn from((file_name, media_type, file_text): (FileName, MediaType, FileText)) -> Self {
        Self {
            file_name,
            media_type,
            file_text,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::download::file::File;
        use crate::download::file::media_type::MediaType;
        use crate::download::file::name::FileName;
        use crate::download::file::text::FileText;

        pub fn file_factory() -> File {
            let file_name = FileName::from(String::from("history.txt"));
            let media_type = MediaType::default();
            let file_text = FileText::from(String::from("history"));
            File::from((file_name, media_type, file_text))
        }
    }

    #[test]
    fn a_file_contains_its_name_its_media_type_and_its_text() {
        let file = fixture::file_factory();

        assert_eq!(file.file_name().text(), "history.txt");
        assert_eq!(file.media_type(), &MediaType::default());
        assert_eq!(file.file_text().text(), "history");
    }
}

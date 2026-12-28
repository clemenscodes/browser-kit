#![cfg(target_arch = "wasm32")]

mod error;

pub use error::DownloaderError;

use browser_application::download::downloader;
use browser_application::download::file::File;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, Document, HtmlAnchorElement, Url, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Downloader {
    document: Document,
}

impl Layer for Downloader {
    type Layer = InfrastructureLayer;
}

impl Adapter for Downloader {}

impl Port for Downloader {}

impl DrivenPort for Downloader {}

impl TryFrom<()> for Downloader {
    type Error = DownloaderError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let maybe_window = web_sys::window();
        Self::try_from(maybe_window)
    }
}

impl TryFrom<Option<Window>> for Downloader {
    type Error = DownloaderError;

    fn try_from(maybe_window: Option<Window>) -> Result<Self, Self::Error> {
        maybe_window
            .and_then(|window| window.document())
            .map(|document| Self { document })
            .ok_or(DownloaderError::DocumentAbsence)
    }
}

impl Downloader {
    fn try_click_anchor(&self, file: &File, address: &str) -> Result<(), JsValue> {
        let file_name = file.file_name().text();
        let click = self
            .document
            .create_element("a")
            .and_then(|element| {
                element
                    .dyn_into::<HtmlAnchorElement>()
                    .map_err(JsValue::from)
            })
            .map(|anchor| {
                anchor.set_href(address);
                anchor.set_download(file_name);
                anchor.click();
            });
        let revocation = Url::revoke_object_url(address);
        click.and(revocation)
    }
}

impl downloader::Downloader for Downloader {
    type DownloaderError = DownloaderError;

    fn try_download_file(&self, file: &File) -> Result<(), Self::DownloaderError> {
        let file_text = JsValue::from(file.file_text().text());
        let blob_parts = Array::of1(&file_text);
        let property_bag = BlobPropertyBag::new();
        property_bag.set_type(file.media_type().text());
        Blob::new_with_str_sequence_and_options(&blob_parts, &property_bag)
            .and_then(|blob| Url::create_object_url_with_blob(&blob))
            .and_then(|address| self.try_click_anchor(file, &address))
            .map_err(DownloaderError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_application::download::downloader::Downloader as DownloaderPort;
    use browser_application::download::file::tests::fixture::file_factory;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn a_download_clicks_an_anchor_to_the_blob_with_the_name_of_the_file() {
        let text = r#"
            HTMLAnchorElement.prototype.click = function () {
                globalThis.file = `${this.download} ${this.href.split(":")[0]}`;
            };
        "#;
        js_sys::eval(text).unwrap();
        let downloader = Downloader::try_from(()).unwrap();
        let file = file_factory();

        downloader.try_download_file(&file).unwrap();

        let file_value = js_sys::eval("globalThis.file").unwrap();
        assert_eq!(file_value.as_string().unwrap(), "history.txt blob");
    }

    #[wasm_bindgen_test]
    fn a_page_without_a_window_is_an_error() {
        let maybe_window = None;

        let downloader = Downloader::try_from(maybe_window);

        assert_eq!(downloader, Err(DownloaderError::DocumentAbsence));
    }
}

#![cfg(target_arch = "wasm32")]

mod error;

pub use error::EntryStoreError;

use browser_application::storage::entry::Entry;
use browser_application::storage::entry::key::EntryKey;
use browser_application::storage::entry::text::EntryText;
use browser_application::storage::{StorageError, store};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use web_sys::{Storage, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryStore {
    storage: Storage,
}

impl Layer for EntryStore {
    type Layer = InfrastructureLayer;
}

impl Adapter for EntryStore {}

impl Port for EntryStore {}

impl DrivenPort for EntryStore {}

impl TryFrom<()> for EntryStore {
    type Error = EntryStoreError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let maybe_window = web_sys::window();
        Self::try_from(maybe_window)
    }
}

impl TryFrom<Option<Window>> for EntryStore {
    type Error = EntryStoreError;

    fn try_from(maybe_window: Option<Window>) -> Result<Self, Self::Error> {
        maybe_window
            .ok_or(EntryStoreError::StorageAbsence)
            .and_then(|window| window.local_storage().map_err(EntryStoreError::from))
            .and_then(|maybe_storage| maybe_storage.ok_or(EntryStoreError::StorageAbsence))
            .map(|storage| Self { storage })
    }
}

impl store::EntryStore for EntryStore {
    type EntryStoreError = EntryStoreError;

    fn try_read_entry(
        &self,
        entry_key: &EntryKey,
    ) -> Result<Entry, StorageError<Self::EntryStoreError>> {
        let entry_key = entry_key.clone();
        match self.storage.get_item(entry_key.text()) {
            Ok(Some(text)) => {
                let entry_text = EntryText::from(text);
                Ok(Entry::from((entry_key, entry_text)))
            }
            Ok(None) => Err(StorageError::EntryAbsence { entry_key }),
            Err(browser_value) => {
                let error = EntryStoreError::from(browser_value);
                Err(StorageError::EntryStore { error })
            }
        }
    }

    fn try_save_entry(&self, entry: &Entry) -> Result<(), Self::EntryStoreError> {
        let key_text = entry.entry_key().text();
        let text = entry.entry_text().text();
        self.storage
            .set_item(key_text, text)
            .map_err(EntryStoreError::from)
    }

    fn try_delete_entry(&self, entry_key: &EntryKey) -> Result<(), Self::EntryStoreError> {
        let key_text = entry_key.text();
        self.storage
            .remove_item(key_text)
            .map_err(EntryStoreError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_application::storage::entry::tests::fixture::entry_factory;
    use browser_application::storage::store::EntryStore as EntryStorePort;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn an_entry_returns_from_the_storage_of_the_browser() {
        let entry_store = EntryStore::try_from(()).unwrap();
        let expectation = entry_factory();
        entry_store.try_save_entry(&expectation).unwrap();

        let entry = entry_store.try_read_entry(expectation.entry_key());

        assert_eq!(entry, Ok(expectation));
    }

    #[wasm_bindgen_test]
    fn a_deleted_entry_is_absent() {
        let entry_store = EntryStore::try_from(()).unwrap();
        let entry_key = EntryKey::from(String::from("theme"));
        let entry_text = EntryText::from(String::from("dark"));
        let entry = Entry::from((entry_key.clone(), entry_text));
        entry_store.try_save_entry(&entry).unwrap();

        entry_store.try_delete_entry(&entry_key).unwrap();

        let outcome = entry_store.try_read_entry(&entry_key);
        assert_eq!(outcome, Err(StorageError::EntryAbsence { entry_key }));
    }

    #[wasm_bindgen_test]
    fn a_text_beyond_the_quota_of_the_storage_is_an_error() {
        let entry_store = EntryStore::try_from(()).unwrap();
        let entry_key = EntryKey::from(String::from("quota"));
        let entry_text = EntryText::from("position".repeat(1024 * 1024));
        let entry = Entry::from((entry_key, entry_text));

        let error = entry_store.try_save_entry(&entry).unwrap_err();

        assert!(error.to_string().contains("QuotaExceededError"));
    }

    #[wasm_bindgen_test]
    fn a_storage_that_throws_on_a_read_is_an_error() {
        let storage: Storage = JsValue::NULL.unchecked_into();
        let entry_store = EntryStore { storage };
        let entry_key = EntryKey::from(String::from("history"));

        let error = entry_store.try_read_entry(&entry_key).unwrap_err();

        assert!(matches!(error, StorageError::EntryStore { .. }));
    }

    #[wasm_bindgen_test]
    fn a_page_without_a_window_is_an_error() {
        let maybe_window = None;

        let entry_store = EntryStore::try_from(maybe_window);

        assert_eq!(entry_store, Err(EntryStoreError::StorageAbsence));
    }
}

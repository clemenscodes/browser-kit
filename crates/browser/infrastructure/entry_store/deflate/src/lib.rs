mod error;

pub use error::EntryStoreError;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use browser_application::storage::entry::Entry;
use browser_application::storage::entry::key::EntryKey;
use browser_application::storage::entry::text::EntryText;
use browser_application::storage::{StorageError, store};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use std::io::{self, Read, Write};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct EntryStore<InnerStore> {
    inner_store: InnerStore,
}

impl<InnerStore> Layer for EntryStore<InnerStore> {
    type Layer = InfrastructureLayer;
}

impl<InnerStore> Adapter for EntryStore<InnerStore> {}

impl<InnerStore> Port for EntryStore<InnerStore> {}

impl<InnerStore> DrivenPort for EntryStore<InnerStore> {}

impl<InnerStore: store::EntryStore> From<InnerStore> for EntryStore<InnerStore> {
    fn from(inner_store: InnerStore) -> Self {
        Self { inner_store }
    }
}

impl<InnerStore: store::EntryStore> EntryStore<InnerStore> {
    fn try_compress_text(entry_text: &EntryText) -> io::Result<EntryText> {
        let compression = Compression::default();
        let mut encoder = DeflateEncoder::new(Vec::new(), compression);
        encoder
            .write_all(entry_text.text().as_bytes())
            .and_then(|()| encoder.finish())
            .map(|bytes| EntryText::from(STANDARD.encode(bytes)))
    }

    fn try_expand_text(
        compressed_text: &EntryText,
    ) -> Result<EntryText, EntryStoreError<InnerStore::EntryStoreError>> {
        let bytes = STANDARD
            .decode(compressed_text.text())
            .map_err(|error| EntryStoreError::Notation { error })?;
        let mut text = String::new();
        DeflateDecoder::new(bytes.as_slice())
            .read_to_string(&mut text)
            .map_err(|error| EntryStoreError::Compression { error })?;
        Ok(EntryText::from(text))
    }
}

impl<InnerStore: store::EntryStore> store::EntryStore for EntryStore<InnerStore> {
    type EntryStoreError = EntryStoreError<InnerStore::EntryStoreError>;

    fn try_read_entry(
        &self,
        entry_key: &EntryKey,
    ) -> Result<Entry, StorageError<Self::EntryStoreError>> {
        match self.inner_store.try_read_entry(entry_key) {
            Ok(compressed_entry) => Self::try_expand_text(compressed_entry.entry_text())
                .map(|entry_text| Entry::from((entry_key.clone(), entry_text)))
                .map_err(|error| StorageError::EntryStore { error }),
            Err(StorageError::EntryAbsence { entry_key }) => {
                Err(StorageError::EntryAbsence { entry_key })
            }
            Err(StorageError::EntryStore { error }) => {
                let error = EntryStoreError::InnerStore { error };
                Err(StorageError::EntryStore { error })
            }
        }
    }

    fn try_save_entry(&self, entry: &Entry) -> Result<(), Self::EntryStoreError> {
        let entry_key = entry.entry_key().clone();
        Self::try_compress_text(entry.entry_text())
            .map(|compressed_text| Entry::from((entry_key, compressed_text)))
            .map_err(EntryStoreError::from)
            .and_then(|compressed_entry| {
                self.inner_store
                    .try_save_entry(&compressed_entry)
                    .map_err(|error| EntryStoreError::InnerStore { error })
            })
    }

    fn try_delete_entry(&self, entry_key: &EntryKey) -> Result<(), Self::EntryStoreError> {
        self.inner_store
            .try_delete_entry(entry_key)
            .map_err(|error| EntryStoreError::InnerStore { error })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_application::storage::entry::tests::fixture::entry_factory;
    use browser_application::storage::store::EntryStore as EntryStorePort;
    use browser_application::storage::store::tests::fixture;

    mod helper {
        use super::*;

        #[derive(Debug)]
        pub(super) struct InnerStore;

        impl Layer for InnerStore {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for InnerStore {}

        impl Port for InnerStore {}

        impl DrivenPort for InnerStore {}

        impl EntryStorePort for InnerStore {
            type EntryStoreError = String;

            fn try_read_entry(
                &self,
                _: &EntryKey,
            ) -> Result<Entry, StorageError<Self::EntryStoreError>> {
                let error = String::from("the store is broken");
                Err(StorageError::EntryStore { error })
            }

            fn try_save_entry(&self, _: &Entry) -> Result<(), Self::EntryStoreError> {
                Err(String::from("the store is broken"))
            }

            fn try_delete_entry(&self, _: &EntryKey) -> Result<(), Self::EntryStoreError> {
                Err(String::from("the store is broken"))
            }
        }

        pub(super) fn read_error_text(text: &str) -> String {
            let entry_key = EntryKey::from(String::from("history"));
            let entry_text = EntryText::from(String::from(text));
            let inner_store = fixture::EntryStore::default();
            let entry = Entry::from((entry_key.clone(), entry_text));
            inner_store.try_save_entry(&entry).unwrap();
            let entry_store = EntryStore::from(inner_store);
            entry_store
                .try_read_entry(&entry_key)
                .unwrap_err()
                .to_string()
        }
    }

    #[test]
    fn an_entry_returns_from_the_store_as_it_was_saved() {
        let entry_store = EntryStore::from(fixture::EntryStore::default());
        let expectation = entry_factory();
        entry_store.try_save_entry(&expectation).unwrap();

        let entry = entry_store.try_read_entry(expectation.entry_key()).unwrap();

        assert_eq!(entry, expectation);
    }

    #[test]
    fn the_inner_store_contains_a_shorter_text_than_the_entry() {
        let entry_store = EntryStore::from(fixture::EntryStore::default());
        let entry = entry_factory();
        entry_store.try_save_entry(&entry).unwrap();

        let compressed_entry = entry_store
            .inner_store
            .try_read_entry(entry.entry_key())
            .unwrap();

        let compressed_text = compressed_entry.entry_text().text();
        assert!(compressed_text.len() < entry.entry_text().text().len());
    }

    #[test]
    fn a_deleted_entry_is_absent() {
        let entry_store = EntryStore::from(fixture::EntryStore::default());
        let entry = entry_factory();
        entry_store.try_save_entry(&entry).unwrap();

        entry_store.try_delete_entry(entry.entry_key()).unwrap();

        let error = entry_store.try_read_entry(entry.entry_key()).unwrap_err();
        assert!(matches!(error, StorageError::EntryAbsence { .. }));
    }

    #[test]
    fn a_text_in_no_notation_of_base64_is_an_error() {
        let text = "not base64!!";

        let error_text = helper::read_error_text(text);

        assert!(error_text.contains("the text is not in base64"));
    }

    #[test]
    fn a_text_that_no_compression_yields_is_an_error() {
        let text = "/////w==";

        let error_text = helper::read_error_text(text);

        assert!(error_text.contains("the bytes are not compressed by deflate"));
    }

    #[test]
    fn an_error_of_the_inner_store_on_a_read_reaches_the_caller() {
        let entry_store = EntryStore::from(helper::InnerStore);
        let entry = entry_factory();

        let error = entry_store.try_read_entry(entry.entry_key()).unwrap_err();

        let expectation = "the store failed: the store is broken";
        assert_eq!(error.to_string(), expectation);
    }

    #[test]
    fn an_error_of_the_inner_store_on_a_save_reaches_the_caller() {
        let entry_store = EntryStore::from(helper::InnerStore);
        let entry = entry_factory();

        let error = entry_store.try_save_entry(&entry).unwrap_err();

        assert_eq!(error.to_string(), "the store is broken");
    }

    #[test]
    fn an_error_of_the_inner_store_on_a_deletion_reaches_the_caller() {
        let entry_store = EntryStore::from(helper::InnerStore);
        let entry = entry_factory();

        let error = entry_store.try_delete_entry(entry.entry_key()).unwrap_err();

        assert_eq!(error.to_string(), "the store is broken");
    }
}
